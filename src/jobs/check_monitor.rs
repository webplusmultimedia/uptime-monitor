use std::time::Instant;

use laravel::cache;
use laravel::http::client::{self, Error, reqwest};
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

use crate::actions::monitors::open_incident;
use crate::events::MonitorChecked;
use crate::mail::{MonitorDown, MonitorRecovered};
use crate::models::{Check, Incident, Monitor, MonitorStatus, User};
use crate::support::internal_addresses::{self, InternetResolver, REFUSED, is_internal_url, was_refused};

pub const TIMEOUT_SECONDS: i64 = 10;
pub const FAILURES_BEFORE_DOWN: i64 = 2;
const LOCK_SECONDS: i64 = 30;

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor_id: u64,
}

#[job]
impl CheckMonitor {
    async fn handle(self) -> laravel::Result<()> {
        let monitor_id = self.monitor_id;

        // Two checks of one monitor must not interleave, or both could open an incident.
        cache::lock(&format!("check-monitor:{monitor_id}"), LOCK_SECONDS.seconds())?
            .get(async || check(monitor_id).await)
            .await?;

        Ok(())
    }
}

async fn check(monitor_id: u64) -> laravel::Result<()> {
    let Some(monitor) = Monitor::find(monitor_id).await? else {
        return Ok(());
    };
    if !monitor.is_active {
        return Ok(());
    }

    let probe = probe(&monitor).await;

    // The probe can take up to ten seconds: skip the result if the monitor was paused,
    // deleted or retargeted meanwhile.
    let Some(mut monitor) = Monitor::find(monitor_id).await? else {
        return Ok(());
    };
    if !monitor.is_active || monitor.url != probe.url || monitor.expected_status != probe.expected_status {
        return Ok(());
    }

    let checked_at = laravel::now();
    create!(Check {
        monitor: &monitor,
        is_up: probe.is_up,
        status_code: probe.status_code,
        response_time_ms: probe.response_time_ms,
        error: probe.error.clone(),
        checked_at: checked_at.clone(),
    })
    .await?;

    let failures = if probe.is_up {
        0
    } else {
        monitor.consecutive_failures + 1
    };
    let status = if probe.is_up {
        MonitorStatus::Up
    } else if failures >= FAILURES_BEFORE_DOWN {
        MonitorStatus::Down
    } else {
        monitor.status
    };

    update!(monitor {
        status,
        consecutive_failures: failures,
        last_checked_at: checked_at.clone(),
        last_response_time_ms: probe.response_time_ms,
    })
    .await?;

    if probe.is_up {
        if let Some(mut incident) = open_incident(&monitor).await? {
            update!(incident {
                resolved_at: checked_at
            })
            .await?;
            let owner = User::find_or_fail(monitor.user_id).await?;
            mail::to(&owner)
                .queue(MonitorRecovered::new(&monitor, &incident)?)
                .await?;
        }
    } else if failures >= FAILURES_BEFORE_DOWN && open_incident(&monitor).await?.is_none() {
        let incident = create!(Incident {
            monitor: &monitor,
            started_at: first_failure_at(&monitor, failures).await?,
            cause: probe.error.unwrap_or_default(),
        })
        .await?;
        let owner = User::find_or_fail(monitor.user_id).await?;
        mail::to(&owner).queue(MonitorDown::new(&monitor, &incident)?).await?;
    }

    MonitorChecked {
        user_id: monitor.user_id,
        monitor_id: monitor.id,
    }
    .dispatch()
    .await?;

    Ok(())
}

async fn first_failure_at(monitor: &Monitor, failures: i64) -> laravel::Result<Timestamp> {
    let series = Check::query()
        .filter(Check::monitor_id.eq(monitor.id))
        .order_by(Check::id.desc())
        .limit(u64::try_from(failures).unwrap_or(1))
        .get()
        .await?;

    Ok(series
        .last()
        .map_or_else(|| laravel::now().into(), |check| check.checked_at))
}

struct Probe {
    url: String,
    expected_status: Option<i64>,
    is_up: bool,
    status_code: Option<i64>,
    response_time_ms: Option<i64>,
    error: Option<String>,
}

async fn probe(monitor: &Monitor) -> Probe {
    let mut probe = Probe {
        url: monitor.url.clone(),
        expected_status: monitor.expected_status,
        is_up: false,
        status_code: None,
        response_time_ms: None,
        error: None,
    };
    if is_internal_url(&monitor.url) {
        probe.error = Some(REFUSED.to_owned());
        return probe;
    }

    let follow_redirects = monitor.expected_status.is_none();
    let request = client::get(&monitor.url)
        .timeout(TIMEOUT_SECONDS.seconds())
        .configure_transport(move |transport| {
            transport.dns_resolver(InternetResolver).redirect(if follow_redirects {
                internal_addresses::redirect_policy()
            } else {
                reqwest::redirect::Policy::none()
            })
        });

    let started = Instant::now();
    let result = request.await;
    let elapsed = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);

    let (is_up, status_code, response_time_ms, error) = match result {
        Ok(response) => {
            let code = i64::from(response.status().as_u16());
            match monitor.expected_status {
                Some(expected) if code == expected => (true, Some(code), Some(elapsed), None),
                Some(expected) => (
                    false,
                    Some(code),
                    Some(elapsed),
                    Some(format!("Code {code} reçu, {expected} attendu")),
                ),
                None if (200..400).contains(&code) => (true, Some(code), Some(elapsed), None),
                None => (false, Some(code), Some(elapsed), Some(format!("Code {code} reçu"))),
            }
        }
        Err(Error::Connection(error)) if error.is_timeout() => (
            false,
            None,
            None,
            Some(format!("Pas de réponse en {TIMEOUT_SECONDS} s")),
        ),
        Err(error) => (false, None, None, Some(describe(&error))),
    };

    Probe {
        is_up,
        status_code,
        response_time_ms,
        error,
        ..probe
    }
}

/// A short French reason for a request that got no response.
fn describe(error: &Error) -> String {
    let detail = error.to_string();
    let reason = if was_refused(error) {
        REFUSED
    } else if matches!(error, Error::Invalid(_)) {
        "URL invalide"
    } else if detail.contains("Connection refused") {
        "Connexion refusée"
    } else if detail.contains("dns error") || detail.contains("failed to lookup address") {
        "Nom de domaine introuvable"
    } else if detail.contains("certificate") || detail.contains("Certificate") || detail.contains("tls") {
        "Certificat TLS invalide"
    } else {
        return format!("Connexion impossible : {detail}");
    };

    reason.to_owned()
}

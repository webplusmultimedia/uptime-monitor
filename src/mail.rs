use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::monitors;
use crate::models::{Incident, Monitor};

#[derive(Mailable)]
#[mail(subject = "{monitor_name} est hors ligne")]
pub struct MonitorDown {
    pub monitor_name: String,
    pub url: String,
    pub cause: String,
    pub started_at: String,
    pub link: String,
}

impl MonitorDown {
    pub fn new(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        Ok(Self {
            monitor_name: monitor.name.clone(),
            url: monitor.url.clone(),
            cause: incident.cause.clone(),
            started_at: format_time(&incident.started_at),
            link: route!(monitors::show, monitor)?,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "{monitor_name} est de nouveau en ligne (après {duration})")]
pub struct MonitorRecovered {
    pub monitor_name: String,
    pub url: String,
    pub cause: String,
    pub started_at: String,
    pub duration: String,
    pub link: String,
}

impl MonitorRecovered {
    pub fn new(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        Ok(Self {
            monitor_name: monitor.name.clone(),
            url: monitor.url.clone(),
            cause: incident.cause.clone(),
            started_at: format_time(&incident.started_at),
            duration: format_duration(incident.duration_seconds().unwrap_or(0)),
            link: route!(monitors::show, monitor)?,
        })
    }
}

fn format_time(time: &laravel::time::Timestamp) -> String {
    time.strftime("%d/%m/%Y à %H:%M UTC").to_string()
}

pub fn format_duration(seconds: i64) -> String {
    let minutes = seconds / 60;
    match minutes {
        0 => format!("{seconds} s"),
        1..60 => format!("{minutes} min"),
        _ => format!("{} h {:02} min", minutes / 60, minutes % 60),
    }
}

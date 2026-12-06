//! Keeps monitors from probing the server's own network, such as its database or admin panels.

use std::error::Error;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use laravel::http::client::reqwest::Url;
use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};
use laravel::http::client::reqwest::redirect::{Attempt, Policy};

pub const REFUSED: &str = "Adresse interne refusée";

const MAX_REDIRECTS: usize = 10;

pub fn is_internal_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_internal_ipv4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(ip) => is_internal_ipv4(ip),
            None => {
                let first = ip.segments()[0];
                ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || first & 0xfe00 == 0xfc00 // unique local, fc00::/7
                    || first & 0xffc0 == 0xfe80 // link-local, fe80::/10
            }
        },
    }
}

fn is_internal_ipv4(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();
    first == 0
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || (first == 100 && (64..128).contains(&second)) // carrier-grade NAT, 100.64.0.0/10
}

/// Whether the URL names the server itself or its network, before any DNS lookup.
pub fn is_internal_url(url: &str) -> bool {
    let Some(host) = Url::parse(url).ok().and_then(|url| url.host_str().map(str::to_owned)) else {
        return false;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']').trim_end_matches('.');

    match host.parse::<IpAddr>() {
        Ok(ip) => is_internal_ip(ip),
        Err(_) => host.eq_ignore_ascii_case("localhost") || host.to_ascii_lowercase().ends_with(".localhost"),
    }
}

/// Resolves names like the system does, but refuses any name that leads inside.
pub struct InternetResolver;

impl Resolve for InternetResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if addrs.iter().any(|addr| is_internal_ip(addr.ip())) {
                return Err(REFUSED.into());
            }

            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

/// Follows redirects, except to an internal address written as an IP, which skips DNS.
pub fn redirect_policy() -> Policy {
    Policy::custom(|attempt: Attempt| {
        if is_internal_url(attempt.url().as_str()) {
            attempt.error(REFUSED)
        } else if attempt.previous().len() >= MAX_REDIRECTS {
            attempt.error("too many redirects")
        } else {
            attempt.follow()
        }
    })
}

/// Whether an error, or one of its causes, is a refused internal address.
pub fn was_refused(error: &(dyn Error + 'static)) -> bool {
    let mut current = Some(error);
    while let Some(error) = current {
        if error.to_string().contains(REFUSED) {
            return true;
        }
        current = error.source();
    }

    false
}

use app::support::internal_addresses::{InternetResolver, is_internal_ip, is_internal_url};
use laravel::http::client::reqwest::dns::Resolve;

#[test]
fn private_and_local_ips_are_internal() {
    for ip in [
        "127.0.0.1",
        "10.0.0.5",
        "172.16.3.4",
        "192.168.1.10",
        "169.254.169.254",
        "100.64.0.1",
        "0.0.0.0",
        "::1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
    ] {
        assert!(is_internal_ip(ip.parse().unwrap()), "{ip} should be internal");
    }
}

#[test]
fn internet_ips_are_not_internal() {
    for ip in ["93.184.216.34", "146.59.230.220", "2606:4700::1111"] {
        assert!(!is_internal_ip(ip.parse().unwrap()), "{ip} should not be internal");
    }
}

#[test]
fn urls_naming_the_server_itself_are_internal() {
    for url in [
        "http://localhost:8000",
        "http://app.localhost/",
        "http://127.0.0.1:6379",
        "http://[::1]/",
        "http://10.0.0.1/admin",
        "http://2130706433/",
    ] {
        assert!(is_internal_url(url), "{url} should be internal");
    }
}

#[test]
fn internet_urls_are_not_internal() {
    for url in ["https://example.com", "https://146.59.230.220/status"] {
        assert!(!is_internal_url(url), "{url} should not be internal");
    }
}

#[laravel::test]
async fn resolver_refuses_names_that_point_inside() {
    let resolved = InternetResolver.resolve("localhost".parse().unwrap()).await;

    assert!(resolved.is_err());
}

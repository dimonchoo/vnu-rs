//! Keeps `?doc=` fetches away from the server's own network: loopback, private,
//! link-local (cloud metadata included), unspecified, multicast and broadcast
//! addresses are refused unless `VNU_ALLOW_PRIVATE_FETCH=1`.
//!
//! Host names are checked by [`PublicOnly`] at connect time, so the address
//! checked is the address connected to, on redirects too. IP literals skip the
//! resolver, so [`check_host`] runs before the request and on every redirect.

use reqwest::Url;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::error::Error;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};

pub const ALLOW_PRIVATE_ENV: &str = "VNU_ALLOW_PRIVATE_FETCH";

pub fn allow_private_from_env() -> bool {
    std::env::var(ALLOW_PRIVATE_ENV).is_ok_and(|value| value == "1")
}

/// A fetch refused because its host is not a public address.
#[derive(Debug)]
pub struct Refused(String);

impl Refused {
    fn host(host: &str) -> Self {
        Refused(format!(
            "Refusing to fetch “{host}”: it is a loopback, private, link-local or other non-public address. Set {ALLOW_PRIVATE_ENV}=1 on the server to allow it."
        ))
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for Refused {}

/// The refusal message, if `error` or one of its causes is a [`Refused`].
pub fn refusal(error: &(dyn Error + 'static)) -> Option<String> {
    let mut current = Some(error);
    while let Some(err) = current {
        if let Some(refused) = err.downcast_ref::<Refused>() {
            return Some(refused.0.clone());
        }
        current = err.source();
    }
    None
}

pub fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => is_public_v6(v6),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    let this_network = a == 0;
    let shared = a == 100 && (64..128).contains(&b);
    !(ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip.is_broadcast()
        || this_network
        || shared)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    let unique_local = first & 0xfe00 == 0xfc00;
    let link_local = first & 0xffc0 == 0xfe80;
    !(ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() || unique_local || link_local)
}

/// Refuses a URL whose host is a non-public IP literal.
pub fn check_host(url: &Url) -> Result<(), Refused> {
    // The URL parser already normalized IPv4 forms such as "2130706433".
    let host = url.host_str().unwrap_or_default();
    match host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
    {
        Ok(ip) if !is_public(ip) => Err(Refused::host(host)),
        _ => Ok(()),
    }
}

/// Resolves host names to their public addresses only.
pub struct PublicOnly;

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let lookup = host.clone();
            let addrs: Vec<SocketAddr> = tokio::task::spawn_blocking(move || {
                (lookup.as_str(), 0)
                    .to_socket_addrs()
                    .map(Iterator::collect)
            })
            .await??;
            let public: Vec<SocketAddr> = addrs
                .into_iter()
                .filter(|addr| is_public(addr.ip()))
                .collect();
            if public.is_empty() {
                return Err(Refused::host(&host).into());
            }
            let addrs: Addrs = Box::new(public.into_iter());
            Ok(addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn public(ip: &str) -> bool {
        is_public(ip.parse().expect("ip"))
    }

    #[test]
    fn refuses_non_public_ipv4() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254",
            "0.0.0.0",
            "0.1.2.3",
            "100.100.100.200",
            "224.0.0.1",
            "255.255.255.255",
        ] {
            assert!(!public(ip), "{ip}");
        }
    }

    #[test]
    fn refuses_non_public_ipv6() {
        for ip in [
            "::1",
            "::",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
        ] {
            assert!(!public(ip), "{ip}");
        }
    }

    #[test]
    fn allows_public_addresses() {
        for ip in [
            "93.184.216.34",
            "172.32.0.1",
            "100.128.0.1",
            "8.8.8.8",
            "2606:4700::1111",
            "::ffff:8.8.8.8",
        ] {
            assert!(public(ip), "{ip}");
        }
    }

    #[test]
    fn checks_ip_literal_hosts() {
        let url = |s: &str| Url::parse(s).expect("url");
        assert!(check_host(&url("http://127.0.0.1:8080/")).is_err());
        assert!(check_host(&url("http://[::1]/")).is_err());
        assert!(check_host(&url("http://169.254.169.254/latest/meta-data/")).is_err());
        assert!(check_host(&url("http://example.com/")).is_ok());
        assert!(check_host(&url("http://8.8.8.8/")).is_ok());
        assert!(check_host(&url("http://2130706433/")).is_err());
    }
}

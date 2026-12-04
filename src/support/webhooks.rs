//! Outgoing webhook safety and signing (SPEC-018).

use hmac::{Hmac, Mac};
use laravel::http::client::{Client, reqwest};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

fn is_restricted_ipv4(address: std::net::Ipv4Addr) -> bool {
    let octets = address.octets();
    address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_unspecified()
        || octets[0] == 169
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
}

/// Creates an isolated HTTP client that cannot follow a webhook redirect
/// into an internal address after the destination has been validated.
pub fn http_client() -> Client {
    Client::new().configure_transport(|transport| transport.redirect(reqwest::redirect::Policy::none()))
}

/// Signs `payload` as `t={unix},v1={hex}` material: the HMAC covers
/// `{timestamp}.{payload}` so receivers can reject stale replays.
pub fn sign(secret: &str, timestamp: i64, payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(format!("{timestamp}.{payload}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Rejects destinations that would let a tenant URL reach internal
/// infrastructure (SSRF): non-HTTP(S) schemes, loopback, link-local
/// (incl. cloud metadata 169.254.169.254), private RFC1918 ranges,
/// `localhost` and `.local` names. DNS-rebinding after validation is a
/// documented residual risk until resolution-pinning exists.
pub fn validate_destination(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("Webhook URL must start with http:// or https://")?;

    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let authority = host_port.rsplit('@').next().unwrap_or("");
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        let (host, suffix) = bracketed.split_once(']').ok_or("Webhook URL has an invalid IP host")?;
        if !suffix.is_empty() && !suffix.starts_with(':') {
            return Err("Webhook URL has an invalid IP host".to_string());
        }
        host.to_lowercase()
    } else {
        authority.split(':').next().unwrap_or("").to_lowercase()
    };

    if host.is_empty() {
        return Err("Webhook URL has no host".to_string());
    }
    if host == "localhost" || host.ends_with(".local") || host == "metadata.google.internal" {
        return Err("Webhook destination is not allowed".to_string());
    }

    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        let blocked = match ip {
            std::net::IpAddr::V4(v4) => is_restricted_ipv4(v4),
            std::net::IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_unique_local()
                    || v6.is_unicast_link_local()
                    || v6.to_ipv4_mapped().is_some_and(is_restricted_ipv4)
            }
        };
        if blocked {
            return Err("Webhook destination is not allowed".to_string());
        }
    }

    Ok(())
}

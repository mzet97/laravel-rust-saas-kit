//! Outgoing webhook safety and signing (SPEC-018).

use hmac::{Hmac, KeyInit, Mac};
use laravel::http::client::{Client, reqwest};
use sha2::Sha256;
use std::net::{IpAddr, SocketAddr};

type HmacSha256 = Hmac<Sha256>;

fn is_restricted_ipv4(address: std::net::Ipv4Addr) -> bool {
    let octets = address.octets();
    address.is_loopback()
        || address.is_private()
        || address.is_link_local()
        || address.is_unspecified()
        || address.is_multicast()
        || address.is_broadcast()
        || octets[0] == 0
        || octets[0] == 169
        || octets[0] >= 240
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 2)
        || (octets[0] == 192 && octets[1] == 88 && octets[2] == 99)
        || (octets[0] == 198 && (18..=19).contains(&octets[1]))
        || (octets[0] == 198 && octets[1] == 51 && octets[2] == 100)
        || (octets[0] == 203 && octets[1] == 0 && octets[2] == 113)
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
}

/// Resolves and validates a webhook destination, then pins the HTTP client to
/// those addresses so DNS rebinding cannot change the destination at connect time.
pub async fn http_client(url: &str) -> Result<Client, String> {
    validate_destination(url)?;
    let parsed = reqwest::Url::parse(url).map_err(|_| "Webhook URL is invalid".to_string())?;
    let host = parsed
        .host_str()
        .ok_or("Webhook URL has no host")?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = parsed.port_or_known_default().ok_or("Webhook URL has no valid port")?;

    let addresses = match host.parse::<IpAddr>() {
        Ok(address) => vec![SocketAddr::new(address, port)],
        Err(_) => tokio::net::lookup_host((host.as_str(), port))
            .await
            .map_err(|_| "Webhook destination could not be resolved".to_string())?
            .collect::<Vec<_>>(),
    };

    client_for_addresses(host, addresses)
}

fn client_for_addresses(host: String, addresses: Vec<SocketAddr>) -> Result<Client, String> {
    if addresses.is_empty() || addresses.iter().any(|address| is_restricted_ip(address.ip())) {
        return Err("Webhook destination is not allowed".to_string());
    }

    Ok(pinned_client(host, addresses))
}

fn pinned_client(host: String, addresses: Vec<SocketAddr>) -> Client {
    Client::new().configure_transport(move |transport| {
        transport
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addresses)
    })
}

fn is_restricted_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => is_restricted_ipv4(v4),
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
                || v6.is_multicast()
                || v6.to_ipv4_mapped().is_some()
                || (v6.segments()[0] == 0x2001 && v6.segments()[1] == 0x0db8)
        }
    }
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
/// `localhost` and `.local` names. Delivery repeats validation against DNS
/// answers and pins those answers for the lifetime of its HTTP client.
pub fn validate_destination(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "Webhook URL is invalid".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Webhook URL must use https://".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("Webhook URL must not include credentials".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or("Webhook URL has no host")?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_lowercase();
    if host == "localhost" || host.ends_with(".local") || host == "metadata.google.internal" {
        return Err("Webhook destination is not allowed".to_string());
    }

    if host.parse::<IpAddr>().is_ok_and(is_restricted_ip) {
        return Err("Webhook destination is not allowed".to_string());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_public_and_private_dns_answers_are_rejected() {
        let addresses = vec!["93.184.216.34:443".parse().unwrap(), "127.0.0.1:443".parse().unwrap()];
        assert!(client_for_addresses("webhook.example".to_string(), addresses).is_err());
    }

    #[tokio::test]
    async fn webhook_http_client_does_not_follow_redirects() {
        let application = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .create();
        application
            .scope(async || {
                let redirect_target = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
                let redirect_target_address = redirect_target.local_addr().unwrap();
                let redirect_target_task = tokio::spawn(async move {
                    let (mut stream, _) = redirect_target.accept().await.unwrap();
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    let mut request = [0; 1024];
                    let _ = stream.read(&mut request).await;
                    stream
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
                        .await
                        .unwrap();
                });

                let redirect_source = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
                let redirect_source_address = redirect_source.local_addr().unwrap();
                let redirect_source_task = tokio::spawn(async move {
                    let (mut stream, _) = redirect_source.accept().await.unwrap();
                    use tokio::io::{AsyncReadExt, AsyncWriteExt};
                    let mut request = [0; 1024];
                    let _ = stream.read(&mut request).await;
                    let location = format!("http://{redirect_target_address}/internal");
                    let response = format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n");
                    stream.write_all(response.as_bytes()).await.unwrap();
                });

                let client = pinned_client("webhook.example".to_string(), vec![redirect_source_address]);
                let response = client
                    .get(format!(
                        "http://webhook.example:{}/hook",
                        redirect_source_address.port()
                    ))
                    .await
                    .unwrap();

                assert_eq!(response.status().as_u16(), 302);
                redirect_source_task.await.unwrap();
                redirect_target_task.abort();
            })
            .await;
    }
}

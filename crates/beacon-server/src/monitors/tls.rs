use chrono::DateTime;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;
use url::Url;
use x509_parser::prelude::*;

#[derive(Debug, Clone, serde::Serialize)]
pub struct TlsCertInfo {
    pub valid: bool,
    pub subject: String,
    pub issuer: String,
    pub valid_from: String,
    pub valid_to: String,
    pub days_remaining: i64,
}

pub async fn inspect_tls_cert(url_str: &str) -> anyhow::Result<TlsCertInfo> {
    let parsed = Url::parse(url_str)?;
    if parsed.scheme() != "https" {
        anyhow::bail!("Not an HTTPS URL");
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("Missing host"))?
        .to_string();
    let port = parsed.port_or_known_default().unwrap_or(443);

    let mut root_store = RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(config));

    let stream = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        TcpStream::connect(format!("{}:{}", host, port)),
    )
    .await??;

    let server_name = ServerName::try_from(host.clone())?;
    let tls_stream = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        connector.connect(server_name, stream),
    )
    .await??;

    let (_, conn) = tls_stream.get_ref();
    let certs = conn
        .peer_certificates()
        .ok_or_else(|| anyhow::anyhow!("No peer certificates"))?;
    let leaf = certs
        .first()
        .ok_or_else(|| anyhow::anyhow!("Empty certificate chain"))?;

    let (_, cert) = X509Certificate::from_der(leaf.as_ref())
        .map_err(|e| anyhow::anyhow!("X509 parse error: {:?}", e))?;

    let subject = cert.subject().to_string();
    let issuer = cert.issuer().to_string();

    let nb_ts = cert.validity().not_before.timestamp();
    let na_ts = cert.validity().not_after.timestamp();

    let valid_from = DateTime::from_timestamp(nb_ts, 0)
        .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default();
    let valid_to = DateTime::from_timestamp(na_ts, 0)
        .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default();

    let now_ts = chrono::Utc::now().timestamp();
    let days_remaining = (na_ts - now_ts) / 86400;
    let valid = now_ts >= nb_ts && now_ts <= na_ts;

    Ok(TlsCertInfo {
        valid,
        subject,
        issuer,
        valid_from,
        valid_to,
        days_remaining,
    })
}

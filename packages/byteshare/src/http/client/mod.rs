mod error;
pub mod models;

use error::ClientError;
use hyper::StatusCode;
use models::{RegisterData, RegisterResponse};
use std::net::IpAddr;

pub struct Client {
    inner: reqwest::Client,
}

impl Client {
    pub fn new(cert_pem: &str, key_pem: &str, fingerprint: &str) -> Result<Self, ClientError> {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        Ok(Self { inner: client })
    }

    pub async fn register(
        &self,
        ip: IpAddr,
        scope_id: Option<u32>,
        port: u16,
        data: &RegisterData,
    ) -> Result<RegisterResponse, ClientError> {
        let url = build_url(ip, scope_id, port, "/register", &[]);
        let res = self
            .inner
            .post(&url)
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&data)?)
            .send()
            .await?;

        if res.status() != StatusCode::OK {
            let status = res.status().as_u16();
            let message = res.text().await.unwrap_or_default();
            return Err(ClientError::Http(status, message));
        }

        let der = res.json::<RegisterResponse>().await?;

        Ok(der)
    }
}

fn build_url(
    ip: IpAddr,
    scope_id: Option<u32>,
    port: u16,
    path: &str,
    params: &[(&str, &str)],
) -> String {
    let host = match (ip, scope_id) {
        (IpAddr::V4(ip), _) => ip.to_string(),
        (IpAddr::V6(ip), Some(scope_id)) => format!("[{ip}%25{scope_id}]"),
        (IpAddr::V6(ip), None) => format!("[{ip}]"),
    };

    let base = format!("http://{}:{}/api{}", host, port, path,);

    if params.is_empty() {
        base
    } else {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter().copied())
            .finish();

        format!("{}?{}", base, query)
    }
}

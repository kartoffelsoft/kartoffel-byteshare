use crate::crypto::hash::sha256;
use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair};
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::{Generate, PrivateKey};

pub struct Credential {
    pub cert_pem: String,
    pub key_pem: String,
    pub fingerprint: String,
}

pub fn generate_credential() -> anyhow::Result<Credential> {
    let key = PrivateKey::generate();
    let key_pair = KeyPair::try_from(key.to_pkcs8_der()?.as_bytes())?;

    let mut params = CertificateParams::default();
    params.distinguished_name = DistinguishedName::new();
    params
        .distinguished_name
        .push(DnType::CommonName, "ByteShare");

    let certificate = params.self_signed(&key_pair)?;

    Ok(Credential {
        cert_pem: certificate.pem(),
        key_pem: key.to_pkcs8_pem(LineEnding::LF)?.to_string(),
        fingerprint: generate_fingerprint(certificate.der()),
    })
}

pub fn generate_fingerprint(data: &[u8]) -> String {
    sha256(data)
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

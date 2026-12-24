#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterData {
    pub id: u32,
    pub alias: String,
    pub http_port: u16,
    pub fingerprint: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterResponse {
    pub alias: String,
    pub fingerprint: String,
}

use std::fmt;

#[derive(Debug)]
pub enum ClientError {
    Http(u16, String),
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Http(status, message) => {
                write!(f, "HTTP error {}: {}", status, message)
            }
            ClientError::Reqwest(err) => write!(f, "{}", err),
            ClientError::Serde(err) => write!(f, "{}", err),
        }
    }
}

impl std::error::Error for ClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ClientError::Http(_, _) => None,
            ClientError::Reqwest(err) => Some(err),
            ClientError::Serde(err) => Some(err),
        }
    }
}

impl From<reqwest::Error> for ClientError {
    fn from(err: reqwest::Error) -> Self {
        ClientError::Reqwest(err)
    }
}

impl From<serde_json::Error> for ClientError {
    fn from(err: serde_json::Error) -> Self {
        ClientError::Serde(err)
    }
}

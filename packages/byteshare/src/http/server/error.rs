use std::fmt;

#[derive(Debug)]
pub enum ServerError {
    Http(u16, String),
    Hyper(hyper::Error),
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServerError::Http(status, message) => {
                write!(f, "HTTP error {}: {}", status, message)
            }
            ServerError::Hyper(error) => write!(f, "{}", error),
        }
    }
}

impl std::error::Error for ServerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ServerError::Http(_, _) => None,
            ServerError::Hyper(error) => Some(error),
        }
    }
}

impl From<hyper::Error> for ServerError {
    fn from(err: hyper::Error) -> Self {
        ServerError::Hyper(err)
    }
}

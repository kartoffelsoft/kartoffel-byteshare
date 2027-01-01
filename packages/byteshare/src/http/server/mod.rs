mod error;
mod models;

use bytes::Bytes;
use error::ServerError;
use http_body_util::BodyExt;
use http_body_util::Full;
use http_body_util::combinators::BoxBody;
use hyper::body::Incoming;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use models::{RegisterData, RegisterResponse};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

const TCP_KEEPALIVE: socket2::TcpKeepalive = socket2::TcpKeepalive::new()
    .with_time(std::time::Duration::from_secs(60))
    .with_interval(std::time::Duration::from_secs(10));

pub enum ServerEvent {
    Register {
        ip: IpAddr,
        scope_id: Option<u32>,
        data: RegisterData,
    },
}

pub struct ServerHandle {
    cancel: CancellationToken,
}

impl ServerHandle {
    pub fn stop(self) {
        self.cancel.cancel();
    }
}

#[derive(Clone)]
pub struct ServerDescriptor {
    pub alias: String,
    pub port: u16,
    pub cert_pem: String,
    pub key_pem: String,
    pub fingerprint: String,
}

#[derive(Clone)]
pub struct ClientDescriptor {
    pub ip: IpAddr,
    pub scope_id: Option<u32>,
}

pub struct ServerState {}

pub struct Server {
    descriptor: Arc<ServerDescriptor>,
    state: Arc<ServerState>,

    cancel: CancellationToken,
    events_rx: Option<mpsc::Receiver<ServerEvent>>,
    events_tx: mpsc::Sender<ServerEvent>,
    ipv6_available: bool,
    task: Mutex<Option<JoinHandle<()>>>,
}

impl Server {
    pub fn new(descriptor: ServerDescriptor) -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();

        let (events_tx, events_rx) = mpsc::channel(16);

        Self {
            descriptor: Arc::new(descriptor),
            state: Arc::new(ServerState {}),
            cancel: CancellationToken::new(),
            events_rx: Some(events_rx),
            events_tx: events_tx,
            ipv6_available: false,
            task: Mutex::new(None),
        }
    }

    pub async fn run(&mut self) -> anyhow::Result<()> {
        let _ = rustls::crypto::ring::default_provider().install_default();

        let ipv4_socket_addr = SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), self.descriptor.port);
        let ipv4_listener = tokio::net::TcpListener::bind(ipv4_socket_addr).await?;

        let port = ipv4_listener.local_addr()?.port();

        let ipv6_socket_addr = SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), port);
        let ipv6_listener = {
            let result = (|| -> anyhow::Result<tokio::net::TcpListener> {
                let socket = socket2::Socket::new(
                    socket2::Domain::IPV6,
                    socket2::Type::STREAM,
                    Some(socket2::Protocol::TCP),
                )?;
                socket.set_only_v6(true)?;
                socket.set_reuse_address(true)?;
                socket.set_nonblocking(true)?;
                socket.bind(&ipv6_socket_addr.into())?;
                socket.listen(1024)?;

                Ok(tokio::net::TcpListener::from_std(socket.into())?)
            })();

            match result {
                Ok(listener) => Some(listener),
                Err(_) => None,
            }
        };

        self.ipv6_available = ipv6_listener.is_some();

        let tracker = TaskTracker::new();

        let task = tokio::spawn({
            let cancel = self.cancel.clone();
            let tracker = tracker.clone();
            let descriptor = self.descriptor.clone();
            let event_tx = self.events_tx.clone();

            async move {
                tokio::select! {
                    result = run_server(
                        ipv4_listener,
                        cancel.clone(),
                        tracker,
                        descriptor.clone(),
                        event_tx.clone(),
                    ) => {

                    }
                }
            }
        });

        *self.task.lock().await = Some(task);

        Ok(())
    }

    pub fn handle(self) -> ServerHandle {
        ServerHandle {
            cancel: self.cancel.clone(),
        }
    }

    pub fn take_events(&mut self) -> mpsc::Receiver<ServerEvent> {
        self.events_rx.take().expect("events_rx already taken")
    }
}

async fn run_server(
    listener: tokio::net::TcpListener,
    cancel: CancellationToken,
    tracker: TaskTracker,
    server_desc: Arc<ServerDescriptor>,
    events_tx: mpsc::Sender<ServerEvent>,
) -> anyhow::Result<()> {
    loop {
        let conn = tokio::select! {
            conn = listener.accept() => {
                match conn {
                    Ok((stream, addr)) => {
                        let _ = stream.set_nodelay(true);
                        let _ = socket2::SockRef::from(&stream).set_tcp_keepalive(&TCP_KEEPALIVE);
                        (stream, addr)
                    }
                    Err(err) => {
                        continue;
                    }
                }
            }
            _ = cancel.cancelled() => {
                break;
            }
        };

        let cancel = cancel.clone();
        let server_desc = server_desc.clone();
        let events_tx = events_tx.clone();

        tracker.spawn(async move {
            tokio::select! {
                _ = serve_connection(conn.0, conn.1, server_desc, events_tx) => {}
                _ = cancel.cancelled() => {}
            }
        });
    }

    Ok(())
}

async fn serve_connection(
    tcp_stream: tokio::net::TcpStream,
    remote_addr: SocketAddr,
    server_desc: Arc<ServerDescriptor>,
    events_tx: mpsc::Sender<ServerEvent>,
) {
    let client_desc = ClientDescriptor {
        ip: remote_addr.ip(),
        scope_id: match remote_addr {
            SocketAddr::V6(remote_addr) if remote_addr.scope_id() != 0 => {
                Some(remote_addr.scope_id())
            }
            _ => None,
        },
    };

    if let Err(err) = serve_http(tcp_stream, (*server_desc).clone(), client_desc, events_tx).await {
        tracing::error!("failed to serve connection: {err}");
    }
}

async fn serve_http(
    tcp_stream: tokio::net::TcpStream,
    server_desc: ServerDescriptor,
    client_desc: ClientDescriptor,
    events_tx: mpsc::Sender<ServerEvent>,
) -> hyper::Result<()> {
    hyper::server::conn::http1::Builder::new()
        .serve_connection(
            TokioIo::new(tcp_stream),
            hyper::service::service_fn(move |mut req: Request<Incoming>| {
                req.extensions_mut()
                    .insert::<ServerDescriptor>(server_desc.clone());
                req.extensions_mut()
                    .insert::<ClientDescriptor>(client_desc.clone());
                req.extensions_mut()
                    .insert::<mpsc::Sender<ServerEvent>>(events_tx.clone());
                serve_request(req)
            }),
        )
        .await
}

async fn serve_request(
    mut req: Request<Incoming>,
) -> Result<Response<BoxBody<Bytes, std::io::Error>>, ServerError> {
    let Some(server_desc) = req.extensions_mut().remove::<ServerDescriptor>() else {
        return Err(ServerError::Http(
            StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            "".to_string(),
        ));
    };

    let Some(client_desc) = req.extensions_mut().remove::<ClientDescriptor>() else {
        return Err(ServerError::Http(
            StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            "".to_string(),
        ));
    };

    let Some(events_tx) = req.extensions_mut().remove::<mpsc::Sender<ServerEvent>>() else {
        return Err(ServerError::Http(
            StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            "".to_string(),
        ));
    };

    let result: Result<Response<BoxBody<Bytes, std::io::Error>>, ServerError> = async {
        match (req.method(), req.uri().path()) {
            (&Method::GET, "/ping") => {
                let body = Full::new(Bytes::from("pong"))
                    .map_err(std::io::Error::other)
                    .boxed();

                Ok(Response::new(body))
            }
            (&Method::POST, "/api/register") => {
                Ok(register(req.into_body(), server_desc, client_desc, events_tx).await?)
            }
            _ => {
                let mut res: Response<BoxBody<Bytes, std::io::Error>> = Response::new(
                    Full::new(Bytes::new())
                        .map_err(std::io::Error::other)
                        .boxed(),
                );
                *res.status_mut() = StatusCode::NOT_FOUND;
                Ok(res)
            }
        }
    }
    .await;

    Ok(result.unwrap_or_else(|err| {
        let body = Full::new(Bytes::from("Internal Server Error"))
            .map_err(std::io::Error::other)
            .boxed();

        Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(body)
            .unwrap()
    }))
}

async fn register(
    body: Incoming,
    server_desc: ServerDescriptor,
    client_desc: ClientDescriptor,
    event_tx: mpsc::Sender<ServerEvent>,
) -> Result<Response<BoxBody<Bytes, std::io::Error>>, ServerError> {
    let bytes = body.collect().await?.to_bytes();
    let data = serde_json::from_slice::<RegisterData>(&bytes)
        .map_err(|err| ServerError::Http(StatusCode::BAD_REQUEST.as_u16(), err.to_string()))?;

    if let Err(err) = event_tx.try_send(ServerEvent::Register {
        ip: client_desc.ip,
        scope_id: client_desc.scope_id,
        data: data,
    }) {
        tracing::trace!("failed to process register message: {err:#}");
    }

    let empty = Full::new(Bytes::new())
        .map_err(std::io::Error::other)
        .boxed();

    let mut res = Response::new(empty);

    *res.status_mut() = StatusCode::OK;
    res.headers_mut().insert(
        hyper::header::CONTENT_TYPE,
        hyper::header::HeaderValue::from_static("application/json"),
    );

    *res.body_mut() = Full::new(Bytes::from(
        serde_json::to_string(&RegisterResponse {
            alias: server_desc.alias,
            fingerprint: server_desc.fingerprint,
        })
        .unwrap_or_else(|_| "{}".to_string()),
    ))
    .map_err(std::io::Error::other)
    .boxed();

    Ok(res)
}

mod multicast;

use crate::http::client::Client;
use crate::http::client::models::RegisterData;
use crate::models::device::{Channel, ChannelStatus, Device};
use multicast::{Multicast, MulticastDescriptor, MulticastEvent, MulticastHandle};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

const DEFAULT_MULTICAST_GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 11);
const DEFAULT_MULTICAST_GROUP_V6: Ipv6Addr = Ipv6Addr::new(0xff12, 0, 0, 0, 0, 0, 0xfd3a, 0xe420);
const DEFAULT_MULTICAST_PORT: u16 = 51117;
const DEFAULT_HTTP_PORT: u16 = 51117;

const ANNOUNCE_DELAYS: [Duration; 3] = [
    Duration::from_millis(100),
    Duration::from_millis(500),
    Duration::from_millis(2000),
];

#[derive(Clone)]
pub struct DiscoveryDescriptor {
    pub id: u32,
    pub alias: String,
    pub group: Ipv4Addr,
    pub group_v6: Option<Ipv6Addr>,
    pub http_port: u16,
    pub multicast_port: u16,
    pub cert_pem: String,
    pub key_pem: String,
    pub fingerprint: String,
}

impl Default for DiscoveryDescriptor {
    fn default() -> Self {
        Self {
            id: 0,
            alias: "unknown".to_string(),
            group: DEFAULT_MULTICAST_GROUP,
            group_v6: Some(DEFAULT_MULTICAST_GROUP_V6),
            http_port: DEFAULT_HTTP_PORT,
            multicast_port: DEFAULT_MULTICAST_PORT,
            cert_pem: "".to_string(),
            key_pem: "".to_string(),
            fingerprint: "0x0000000000".to_string(),
        }
    }
}

pub enum DiscoveryEvent {
    Found {
        alias: String,
        fingerprint: String,
        ip_str: String,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryMessage {
    pub id: u32,
    pub alias: String,
    pub http_port: u16,
    pub fingerprint: String,
}

#[derive(Clone)]
pub struct DiscoveryHandle {
    descriptor: Arc<DiscoveryDescriptor>,
    cancel: CancellationToken,
    devices: Arc<Mutex<Vec<Device>>>,
    events_tx: mpsc::Sender<DiscoveryEvent>,
    multicast: Option<MulticastHandle>,
}

impl DiscoveryHandle {
    pub fn stop(self) {
        self.cancel.cancel();
    }

    pub fn devices(&self) -> MutexGuard<'_, Vec<Device>> {
        self.devices.lock().unwrap()
    }

    pub async fn announce(&self) {
        if let Some(multicast) = &self.multicast {
            for delay in ANNOUNCE_DELAYS {
                tokio::select! {
                    _ = self.cancel.cancelled() => return,
                    _ = tokio::time::sleep(delay) => {}
                }

                let message = DiscoveryMessage {
                    id: self.descriptor.id,
                    alias: self.descriptor.alias.clone(),
                    http_port: self.descriptor.http_port,
                    fingerprint: self.descriptor.fingerprint.clone(),
                };

                let payload = match serde_json::to_vec(&message) {
                    Ok(payload) => payload,
                    Err(err) => {
                        tracing::error!("failed to serialize multicast message: {err:#}");
                        return;
                    }
                };

                multicast.send(&payload).await;
            }
        }
    }

    pub fn device_by_fingerprint(&self, fingerprint: &str) -> Option<Device> {
        self.devices
            .lock()
            .unwrap()
            .iter()
            .find(|device| device.fingerprint == fingerprint)
            .cloned()
    }

    pub async fn register_device(
        &self,
        ip: IpAddr,
        scope_id: Option<u32>,
        port: u16,
        id: u32,
        alias: String,
        fingerprint: String,
    ) {
        let mut devices = self.devices.lock().unwrap();
        match devices
            .iter_mut()
            .find(|device| device.fingerprint == fingerprint)
        {
            Some(device) => {
                let mut seen = HashSet::new();
                device
                    .channels
                    .retain(|channel, _| seen.insert((channel.ip, channel.scope_id)));
                device
                    .channels
                    .insert(Channel { ip, scope_id, port }, ChannelStatus::Available);
            }
            None => {
                let device = Device {
                    id,
                    alias: alias.clone(),
                    fingerprint: fingerprint.clone(),
                    channels: HashMap::from([(
                        Channel { ip, scope_id, port },
                        ChannelStatus::Available,
                    )]),
                };
                devices.push(device.clone());

                let ip_str = match scope_id {
                    Some(scope_id) => format!("{}/{}", ip, scope_id),
                    None => format!("{}", ip),
                };
                let event = DiscoveryEvent::Found {
                    alias,
                    fingerprint,
                    ip_str,
                };
                if let Err(err) = self.events_tx.try_send(event) {
                    tracing::error!("failed to send a discovery event: {err}")
                }
            }
        }
    }
}

pub struct Discovery {
    descriptor: Arc<DiscoveryDescriptor>,

    cancel: CancellationToken,
    devices: Arc<Mutex<Vec<Device>>>,
    events_rx: Option<mpsc::Receiver<DiscoveryEvent>>,
    events_tx: mpsc::Sender<DiscoveryEvent>,
    multicast: Option<MulticastHandle>,
}

impl Discovery {
    pub fn new(descriptor: DiscoveryDescriptor) -> Self {
        let (events_tx, events_rx) = mpsc::channel(64);

        Self {
            descriptor: Arc::new(descriptor),
            cancel: CancellationToken::new(),
            devices: Arc::new(Mutex::new(Vec::new())),
            events_rx: Some(events_rx),
            events_tx: events_tx,
            multicast: None,
        }
    }

    pub async fn run(&mut self) -> anyhow::Result<()> {
        let mut multicast = Multicast::new(MulticastDescriptor {
            group: self.descriptor.group,
            group_v6: self.descriptor.group_v6,
            port: self.descriptor.multicast_port,
        });
        multicast.run().await?;
        let mut multicast_events = multicast.take_events();
        self.multicast = Some(multicast.handle());

        let fingerprint = self.descriptor.fingerprint.clone();

        tokio::spawn({
            let descriptor = self.descriptor.clone();
            let cancel = self.cancel.clone();
            let multicast = self.multicast.clone().unwrap();

            async move {
                loop {
                    tokio::select! {
                        event = multicast_events.recv() => {
                            let Some(event) = event else {
                                break;
                            };

                            match event {
                                MulticastEvent::Packet {
                                    ip,
                                    scope_id,
                                    payload,
                                } => {
                                    let message = match serde_json::from_slice::<DiscoveryMessage>(&payload) {
                                        Ok(message) => message,
                                        Err(err) => {
                                            tracing::trace!("failed to parse multicast packet: {err:#}");
                                            continue;
                                        }
                                    };

                                    if message.fingerprint == fingerprint {
                                        continue;
                                    }

                                    tokio::spawn(serve_discovery_message(
                                        ip,
                                        scope_id,
                                        message,
                                        descriptor.clone(),
                                    ));
                                }
                                MulticastEvent::Err => {

                                }
                            }
                        }
                        _ = cancel.cancelled() => {
                            multicast.stop();
                            break;
                        }
                    }
                }
            }
        });
        Ok(())
    }

    pub fn handle(&mut self) -> DiscoveryHandle {
        DiscoveryHandle {
            descriptor: self.descriptor.clone(),
            cancel: self.cancel.clone(),
            devices: self.devices.clone(),
            events_tx: self.events_tx.clone(),
            multicast: self.multicast.clone(),
        }
    }

    pub fn take_events(&mut self) -> mpsc::Receiver<DiscoveryEvent> {
        self.events_rx.take().expect("events_rx already taken")
    }
}

async fn serve_discovery_message(
    ip: IpAddr,
    scope_id: Option<u32>,
    message: DiscoveryMessage,
    descriptor: Arc<DiscoveryDescriptor>,
) {
    let client = match Client::new(
        &descriptor.cert_pem,
        &descriptor.key_pem,
        &message.fingerprint,
    ) {
        Ok(client) => client,
        Err(err) => {
            tracing::error!("failed to create a client: {err}");
            return;
        }
    };

    let data = RegisterData {
        id: descriptor.id,
        alias: descriptor.alias.clone(),
        http_port: descriptor.http_port,
        fingerprint: descriptor.fingerprint.clone(),
    };

    client
        .register(ip, scope_id, message.http_port, &data)
        .await;
}

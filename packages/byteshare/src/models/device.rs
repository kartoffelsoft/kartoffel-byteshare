use std::collections::HashMap;
use std::net::IpAddr;

#[derive(Clone)]
pub struct Device {
    pub id: u32,
    pub alias: String,
    pub fingerprint: String,
    pub channels: HashMap<Channel, ChannelStatus>,
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Channel {
    pub ip: IpAddr,
    pub scope_id: Option<u32>,
    pub port: u16,
}

#[derive(Clone)]
pub enum ChannelStatus {
    Available,
    NotReachable,
}

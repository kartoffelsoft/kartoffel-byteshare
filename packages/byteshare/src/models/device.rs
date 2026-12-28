use std::collections::HashMap;
use std::fmt;
use std::net::IpAddr;

#[derive(Clone)]
pub struct Device {
    pub id: u32,
    pub alias: String,
    pub fingerprint: String,
    pub channels: HashMap<Channel, ChannelStatus>,
}

impl Device {
    pub fn best_channels(&self) -> Vec<&Channel> {
        let mut channels: Vec<_> = self.channels.iter().collect();
        channels.sort_by_key(|(channel, status)| {
            std::cmp::Reverse((**status == ChannelStatus::Available, channel.is_ipv6()))
        });
        channels.into_iter().map(|(channel, _)| channel).collect()
    }
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Channel {
    pub ip: IpAddr,
    pub scope_id: Option<u32>,
    pub port: u16,
}

impl Channel {
    pub fn is_ipv6(&self) -> bool {
        matches!(self.scope_id, None)
    }
}

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.scope_id {
            Some(scope_id) => write!(f, "[{}%{}]", self.ip, scope_id),
            None => write!(f, "{}", self.ip),
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
pub enum ChannelStatus {
    Available,
    NotReachable,
}

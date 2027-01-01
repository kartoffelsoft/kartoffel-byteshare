mod key;
mod keyboard;
mod ui;

use crate::storage::Storage;
use crate::{Args, Command};
use byteshare::discovery::{Discovery, DiscoveryDescriptor, DiscoveryEvent, DiscoveryHandle};
use byteshare::http::server::{Server, ServerDescriptor, ServerEvent, ServerHandle};
use key::{Key, KeyCode};
use keyboard::{Keyboard, KeyboardEvent};
use std::ops::ControlFlow;
use ui::models::device::DeviceViewData;
use ui::models::log::LogCategory;
use ui::{Ui, UiCommand};

enum AppEvent {
    Discovery(DiscoveryEvent),
    Keyboard(KeyboardEvent),
    Server(ServerEvent),
}

struct App {
    server: ServerHandle,
    discovery: DiscoveryHandle,
    storage: Storage,
    ui: Ui,
}

impl App {
    async fn dispatch(&mut self, event: AppEvent) -> ControlFlow<()> {
        match event {
            AppEvent::Discovery(event) => {
                self.handle_discovery(event).await;
            }
            AppEvent::Keyboard(event) => {
                if event.key.code == KeyCode::Char('c') && event.key.modifiers.control {
                    return ControlFlow::Break(());
                }
                self.handle_keyboard(event).await;
            }
            AppEvent::Server(event) => {
                self.handle_server(event).await;
            }
        }

        ControlFlow::Continue(())
    }

    async fn handle_discovery(&mut self, event: DiscoveryEvent) {
        match event {
            DiscoveryEvent::Found {
                alias,
                fingerprint,
                ip_str,
            } => {
                self.ui
                    .log(LogCategory::Discovery, &format!("{} ({ip_str})", &alias));
            }
        }
    }

    async fn handle_keyboard(&mut self, event: KeyboardEvent) {
        if self.ui.is_screen_active() {
            self.ui.on_key(event.key);
            let commands = std::mem::take(&mut self.ui.commands);
            for command in commands {
                match command {
                    UiCommand::FileShare { fingerprint } => {
                        if let Some(device) = self.discovery.device_by_fingerprint(&fingerprint) {
                            self.ui.open_file_picker(device.fingerprint, device.alias);
                        }
                    }
                    UiCommand::ScreenShare { fingerprint } => {}
                }
            }
            return;
        }

        let KeyCode::Char(c) = event.key.code else {
            return;
        };

        match c.to_ascii_uppercase() {
            'D' => {
                let items = self
                    .discovery
                    .devices()
                    .iter()
                    .map(|device| DeviceViewData {
                        id: device.id,
                        alias: device.alias.clone(),
                        ip_str: device
                            .best_channels()
                            .first()
                            .map(|channel| channel.to_string())
                            .unwrap_or_default(),
                        fingerprint: device.fingerprint.clone(),
                    })
                    .collect();
                self.ui.open_device_list(items);
            }
            _ => {}
        }
    }

    async fn handle_server(&mut self, event: ServerEvent) {
        match event {
            ServerEvent::Register { ip, scope_id, data } => {
                if self.storage.fingerprint == data.fingerprint {
                    return;
                }

                self.discovery
                    .register_device(
                        ip,
                        scope_id,
                        data.http_port,
                        data.id,
                        data.alias.clone(),
                        data.fingerprint.clone(),
                    )
                    .await;
            }
        }
    }
}

pub async fn run(args: Args) -> anyhow::Result<()> {
    let mut storage = Storage::default();
    std::fs::create_dir_all(&storage.config_dir)?;

    if let Some(id) = args.id {
        storage.id = id;
    }

    if let Some(alias) = args.alias {
        storage.alias = alias;
    }

    if let Some(http_port) = args.http_port {
        storage.http_port = http_port;
    }

    if let Some(multicast_port) = args.multicast_port {
        storage.multicast_port = multicast_port;
    }

    let _ = storage.load_credential();

    run_default(storage).await
}

async fn run_default(storage: Storage) -> anyhow::Result<()> {
    let mut server = Server::new(ServerDescriptor {
        alias: storage.alias.clone(),
        port: storage.http_port,
        cert_pem: storage.cert_pem.clone(),
        key_pem: storage.key_pem.clone(),
        fingerprint: storage.fingerprint.clone(),
    });
    server.run().await?;
    let mut server_events = server.take_events();

    let mut discovery = Discovery::new(DiscoveryDescriptor {
        id: storage.id,
        alias: storage.alias.clone(),
        http_port: storage.http_port,
        multicast_port: storage.multicast_port,
        fingerprint: storage.fingerprint.clone(),
        ..DiscoveryDescriptor::default()
    });
    discovery.run().await?;
    let mut discovery_events = discovery.take_events();

    let mut keyboard: Keyboard = Keyboard::new();
    keyboard.run()?;
    let mut keyboard_events = keyboard.take_events();

    let mut app = App {
        server: server.handle(),
        discovery: discovery.handle(),
        storage,
        ui: Ui::new(),
    };

    tokio::spawn({
        let discovery = app.discovery.clone();
        async move {
            discovery.announce().await;
        }
    });

    app.ui.print(&format_system_info(&app.storage));

    loop {
        let event = tokio::select! {
            Some(event) = discovery_events.recv() => AppEvent::Discovery(event),
            Some(event) = server_events.recv() => AppEvent::Server(event),
            Some(event) = keyboard_events.recv() => AppEvent::Keyboard(event),
            else => break,
        };

        if app.dispatch(event).await.is_break() {
            break;
        }
    }

    app.server.stop();
    app.discovery.stop();

    Ok(())
}

fn format_system_info(storage: &Storage) -> String {
    format!(
        concat!(
            "ByteShare CLI\n",
            "ID: {}\n",
            "Alias: {}\n",
            "HTTP port: {}\n",
            "Multicast port: {}\n",
            "Fingerprint: {}\n"
        ),
        storage.id, storage.alias, storage.http_port, storage.multicast_port, storage.fingerprint,
    )
}

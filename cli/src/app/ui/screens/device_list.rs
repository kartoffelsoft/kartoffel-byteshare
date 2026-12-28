use crate::app::ui::models::device::DeviceViewData;
use crate::app::{Key, KeyCode};
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph};
use std::io::Stdout;

pub enum DeviceListCommand {
    Close,
    FileShare { fingerprint: String },
    ScreenShare { fingerprint: String },
}

pub struct DeviceList {
    pub commands: Vec<DeviceListCommand>,

    devices: Vec<DeviceViewData>,
    list_state: ListState,
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl DeviceList {
    pub fn new(devices: Vec<DeviceViewData>) -> anyhow::Result<Self> {
        execute!(std::io::stdout(), EnterAlternateScreen, cursor::Hide)?;

        let mut device_list = Self {
            commands: Vec::new(),
            devices,
            list_state: ListState::default(),
            terminal: Terminal::new(CrosstermBackend::new(std::io::stdout()))?,
        };

        if !device_list.devices.is_empty() {
            device_list.list_state.select(Some(0));
        }

        device_list.render();
        Ok(device_list)
    }

    pub fn delete(self) {
        let _ = execute!(
            std::io::stdout(),
            Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            LeaveAlternateScreen,
            cursor::Show
        );
    }

    pub fn render(&mut self) {
        let help = Span::raw(" ↑/↓: navigate  Enter: send  Esc: close");
        let _ = self.terminal.draw(|frame| {
            let areas: [Rect; 2] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

            let list = List::new(
                self.devices
                    .iter()
                    .map(|item| ListItem::new(format!("{} ({})", item.alias, item.ip_str))),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title_top(" Devices "),
            )
            .highlight_symbol("▶ ")
            .highlight_spacing(HighlightSpacing::Always)
            .highlight_style(Style::default().fg(Color::White));

            frame.render_stateful_widget(list, areas[0], &mut self.list_state);
            frame.render_widget(Paragraph::new(help), areas[1]);
        });
    }

    pub fn on_key(&mut self, key: Key) {
        match key.code {
            KeyCode::Up => {}
            KeyCode::Down => {}
            KeyCode::Enter => {
                if let Some(device) = self.current_device() {
                    self.commands.push(DeviceListCommand::FileShare {
                        fingerprint: device.fingerprint.clone(),
                    })
                }
            }
            KeyCode::Esc => self.commands.push(DeviceListCommand::Close),
            _ => {}
        }
    }

    fn current_device(&self) -> Option<&DeviceViewData> {
        match self
            .list_state
            .selected()
            .and_then(|index| self.devices.get(index))
        {
            Some(device) => Some(device),
            None => None,
        }
    }
}

use crate::app::{Key, KeyCode};
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::widgets::ListState;
use std::io::Stdout;

pub enum DeviceListCommand {
    Close,
}

pub struct DeviceList {
    pub commands: Vec<DeviceListCommand>,

    state: ListState,
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl DeviceList {
    pub fn new() -> anyhow::Result<Self> {
        execute!(std::io::stdout(), EnterAlternateScreen, cursor::Hide)?;

        let mut device_list = Self {
            commands: Vec::new(),
            state: ListState::default(),
            terminal: Terminal::new(CrosstermBackend::new(std::io::stdout()))?,
        };
        device_list.draw();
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

    pub fn draw(&mut self) {}

    pub fn on_key(&mut self, key: Key) {
        match key.code {
            KeyCode::Esc => self.commands.push(DeviceListCommand::Close),
            _ => {}
        }
    }
}

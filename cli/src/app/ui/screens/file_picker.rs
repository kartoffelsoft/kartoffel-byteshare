use crate::app::{Key, KeyCode};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io::Stdout;

pub enum FilePickerCommand {
    Close,
}

pub struct FilePicker {
    pub commands: Vec<FilePickerCommand>,

    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl FilePicker {
    pub fn new(fingerprint: String, alias: String) -> anyhow::Result<Self> {
        Ok(Self {
            commands: Vec::new(),
            terminal: Terminal::new(CrosstermBackend::new(std::io::stdout()))?,
        })
    }

    pub fn on_key(&mut self, key: Key) {
        match key.code {
            KeyCode::Esc => self.commands.push(FilePickerCommand::Close),
            _ => {}
        }
    }

    pub fn render(&mut self) {}
}

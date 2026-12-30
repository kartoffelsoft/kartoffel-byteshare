use crate::app::{Key, KeyCode};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, HighlightSpacing, List, ListItem, ListState, Paragraph};
use ratatui_explorer::{File, FileExplorer};
use std::io::Stdout;

pub enum FilePickerCommand {
    Close,
}

pub struct FilePicker {
    pub commands: Vec<FilePickerCommand>,

    fingerprint: String,
    alias: String,

    explorer: FileExplorer,
    list_state: ListState,
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl FilePicker {
    pub fn new(fingerprint: String, alias: String) -> anyhow::Result<Self> {
        let mut file_picker = Self {
            fingerprint,
            alias,
            commands: Vec::new(),
            explorer: FileExplorer::new()?,
            list_state: ListState::default(),
            terminal: Terminal::new(CrosstermBackend::new(std::io::stdout()))?,
        };

        if !file_picker.explorer.files().is_empty() {
            file_picker.list_state.select(Some(0));
        }

        Ok(file_picker)
    }

    pub fn on_key(&mut self, key: Key) {
        match key.code {
            KeyCode::Esc => self.commands.push(FilePickerCommand::Close),
            _ => {}
        }
    }

    pub fn render(&mut self) {
        let help =
            Span::raw(" Type: filter  ←/→: folder  Space: select  Enter: confirm  Esc: close");
        let _ = self.terminal.draw(|frame| {
            let areas: [Rect; 3] = Layout::vertical([
                Constraint::Fill(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .areas(frame.area());

            let files: Vec<ListItem> = self
                .explorer
                .files()
                .iter()
                .map(|file| ListItem::new(file.name.clone()))
                .collect();

            let list = List::new(files)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title_top(" Devices "),
                )
                .highlight_symbol("▶ ")
                .highlight_spacing(HighlightSpacing::Always)
                .highlight_style(Style::default().fg(Color::White));

            frame.render_stateful_widget(list, areas[0], &mut self.list_state);
            frame.render_widget(Paragraph::new(help), areas[2]);
        });
    }
}

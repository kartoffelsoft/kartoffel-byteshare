use crate::app::ui::models::device::DeviceViewData;
use crate::app::{Key, KeyCode};
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Span;
use ratatui::widgets::{ListState, Paragraph};
use std::io::Stdout;

pub enum DeviceListCommand {
    Close,
}

pub struct DeviceList {
    pub commands: Vec<DeviceListCommand>,

    items: Vec<DeviceViewData>,
    list_state: ListState,
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl DeviceList {
    pub fn new(items: Vec<DeviceViewData>) -> anyhow::Result<Self> {
        execute!(std::io::stdout(), EnterAlternateScreen, cursor::Hide)?;

        let mut device_list = Self {
            commands: Vec::new(),
            items,
            list_state: ListState::default(),
            terminal: Terminal::new(CrosstermBackend::new(std::io::stdout()))?,
        };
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

            frame.render_widget(Paragraph::new(help), areas[1]);
        });
    }

    pub fn on_key(&mut self, key: Key) {
        match key.code {
            KeyCode::Esc => self.commands.push(DeviceListCommand::Close),
            _ => {}
        }
    }
}

pub mod models;
mod screens;

use crate::app::Key;
use crossterm::QueueableCommand;
use crossterm::style::{Color, Print, Stylize};
use crossterm::terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};
use models::device::DeviceViewData;
use models::log::LogCategory;
use screens::{DeviceList, DeviceListCommand, FilePicker, FilePickerCommand, Screen};
use std::io::{Stdout, Write, stdout};

pub enum UiCommand {
    FileShare { fingerprint: String },
    ScreenShare { fingerprint: String },
}

pub struct Ui {
    pub commands: Vec<UiCommand>,

    screen: Screen,
    stdout: Stdout,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            screen: Screen::None,
            stdout: stdout(),
        }
    }

    pub fn is_screen_active(&self) -> bool {
        !matches!(self.screen, Screen::None)
    }

    pub fn on_key(&mut self, key: Key) {
        match &mut self.screen {
            Screen::DeviceList(screen) => {
                screen.on_key(key);

                let commands = std::mem::take(&mut screen.commands);
                for command in commands {
                    match command {
                        DeviceListCommand::Close => {
                            self.set_screen(Screen::None);
                        }
                        DeviceListCommand::FileShare { fingerprint } => {
                            self.commands.push(UiCommand::FileShare { fingerprint })
                        }
                        _ => {}
                    }
                }
            }
            Screen::FilePicker(screen) => {
                screen.on_key(key);

                let commands = std::mem::take(&mut screen.commands);
                for command in commands {
                    match command {
                        FilePickerCommand::Close => {
                            self.set_screen(Screen::None);
                        }
                    }
                }
            }
            Screen::None => {}
        }
    }

    pub fn log(&mut self, category: LogCategory, text: &str) {
        for (i, line) in text.lines().enumerate() {
            let s = match i {
                0 => format!("{} {line}\r\n", category.to_color_string()),
                _ => format!("  {line}\r\n"),
            };
            _ = self.stdout.queue(Print(s));
        }
        _ = self.stdout.flush();
    }

    pub fn print(&mut self, text: &str) {
        for (i, line) in text.lines().enumerate() {
            let s = format!("{line}\r\n");
            _ = self.stdout.queue(Print(s));
        }
        _ = self.stdout.flush();
    }

    pub fn open_device_list(&mut self, items: Vec<DeviceViewData>) {
        match DeviceList::new(items) {
            Ok(screen) => {
                self.set_screen(Screen::DeviceList(screen));
            }
            Err(err) => {}
        }
    }

    pub fn open_file_picker(&mut self, fingerprint: String, alias: String) {
        match FilePicker::new(fingerprint, alias) {
            Ok(screen) => {
                self.set_screen(Screen::FilePicker(screen));
            }
            Err(err) => {}
        }
    }

    fn set_screen(&mut self, screen: Screen) {
        match (&self.screen, &screen) {
            (Screen::None, Screen::None) => {}
            (Screen::None, _) => {
                let _ = execute!(std::io::stdout(), EnterAlternateScreen, cursor::Hide);
            }
            (_, Screen::None) => {
                let _ = execute!(
                    std::io::stdout(),
                    Clear(ClearType::All),
                    cursor::MoveTo(0, 0),
                    LeaveAlternateScreen,
                    cursor::Show
                );
            }
            _ => {
                let _ = execute!(
                    std::io::stdout(),
                    Clear(ClearType::All),
                    cursor::MoveTo(0, 0)
                );
            }
        }
        self.screen = screen;

        match &mut self.screen {
            Screen::None => {}
            Screen::DeviceList(screen) => screen.render(),
            Screen::FilePicker(screen) => screen.render(),
        }
    }
}

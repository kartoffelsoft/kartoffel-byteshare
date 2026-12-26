mod screens;

use crate::app::Key;
use crossterm::QueueableCommand;
use crossterm::style::{Color, Print, Stylize};
use screens::{DeviceList, DeviceListCommand, Screen};
use std::io::{Stdout, Write, stdout};

#[derive(Clone, Copy)]
pub enum LogCategory {
    Discovery,
    Receive,
    Send,
}

impl std::fmt::Display for LogCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            LogCategory::Discovery => "D",
            LogCategory::Receive => "R",
            LogCategory::Send => "S",
        };
        write!(f, "{}", s)
    }
}

impl LogCategory {
    fn to_color_string(self) -> String {
        let c = match self {
            LogCategory::Discovery => Color::Cyan,
            LogCategory::Receive => Color::Green,
            LogCategory::Send => Color::Magenta,
        };
        self.to_string().with(c).to_string()
    }
}

pub struct Ui {
    screen: Screen,
    stdout: Stdout,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            screen: Screen::None,
            stdout: stdout(),
        }
    }

    pub fn is_screen_active(&self) -> bool {
        !matches!(self.screen, Screen::None)
    }

    pub fn on_key(&mut self, key: Key) {
        match &mut self.screen {
            Screen::DeviceList(device_list) => {
                device_list.on_key(key);
                let commands = std::mem::take(&mut device_list.commands);

                for command in commands {
                    match command {
                        DeviceListCommand::Close => {
                            match std::mem::replace(&mut self.screen, Screen::None) {
                                Screen::DeviceList(list) => list.delete(),
                                _ => {}
                            }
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

    pub fn open_device_list(&mut self) {
        match DeviceList::new() {
            Ok(device_list) => {
                self.screen = Screen::DeviceList(device_list);
            }
            Err(err) => {}
        }
    }
}

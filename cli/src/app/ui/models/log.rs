use crossterm::style::{Color, Stylize};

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
    pub fn to_color_string(self) -> String {
        let c = match self {
            LogCategory::Discovery => Color::Cyan,
            LogCategory::Receive => Color::Green,
            LogCategory::Send => Color::Magenta,
        };
        self.to_string().with(c).to_string()
    }
}

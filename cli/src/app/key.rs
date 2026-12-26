pub(super) struct Key {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

#[derive(PartialEq)]
pub(super) enum KeyCode {
    Char(char),
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Esc,
    Other,
}

pub(super) struct KeyModifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
}

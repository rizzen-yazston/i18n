// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

#[derive(Default, Debug, Clone, PartialEq)]
pub enum Direction {
    Left,
    #[default]
    Right,
    Up,
    Down,
}

impl Direction {
    #[allow(dead_code)]
    fn as_str(&self) -> &str {
        match self {
            Direction::Left => "Left",
            Direction::Right => "Right",
            Direction::Up => "Up",
            Direction::Down => "Down",
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq)]
pub enum ScriptDirection {
    #[default]
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
    RightDown,
    RightUp,
    LeftDown,
    LeftUp,
}

impl ScriptDirection {
    pub fn directions(&self) -> (Direction, Direction) {
        match self {
            ScriptDirection::DownRight => (Direction::Down, Direction::Right),
            ScriptDirection::DownLeft => (Direction::Down, Direction::Left),
            ScriptDirection::UpRight => (Direction::Up, Direction::Right),
            ScriptDirection::UpLeft => (Direction::Up, Direction::Left),
            ScriptDirection::RightDown => (Direction::Right, Direction::Down),
            ScriptDirection::RightUp => (Direction::Right, Direction::Up),
            ScriptDirection::LeftDown => (Direction::Left, Direction::Down),
            ScriptDirection::LeftUp => (Direction::Left, Direction::Up),
        }
    }

    pub fn line(&self) -> Direction {
        self.directions().0
    }

    pub fn grapheme(&self) -> Direction {
        self.directions().1
    }

    #[allow(dead_code)]
    fn as_str(&self) -> &str {
        match self {
            ScriptDirection::DownRight => "DownRight",
            ScriptDirection::DownLeft => "DownLeft",
            ScriptDirection::UpRight => "UpRight",
            ScriptDirection::UpLeft => "UpLeft",
            ScriptDirection::RightDown => "RightDown",
            ScriptDirection::RightUp => "RightUp",
            ScriptDirection::LeftDown => "LeftDown",
            ScriptDirection::LeftUp => "LeftUp",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Category {
    Logographic, // Includes Hieroglyphic and Cuneiform scripts
    Alphabetic,
    Abugida, // Also known as Alphasyllabary
    Abjad,   // Includes Shorthand scripts
    Syllabic,
    Ideographic, // Includes Japanese and Chinese scripts
    Special,     // Includes private use codes
}

impl Category {
    #[allow(dead_code)]
    fn as_str(&self) -> &str {
        match self {
            Category::Logographic => "Logographic",
            Category::Alphabetic => "Alphabetic",
            Category::Abugida => "Abugida",
            Category::Abjad => "Abjad",
            Category::Syllabic => "Syllabic",
            Category::Ideographic => "Ideographic",
            Category::Special => "Special",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScriptData {
    pub category: Category,
    pub directions: Vec<ScriptDirection>,
    pub historic: bool,
}

// This file is part of `i18n_utility-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_utility-rizzen-yazston` crate.

//! This module expands the ICU4X `Directionality` enum that only supports the
//! grapheme flow direction within a line of text.
//!
//! Simple enum types for text flow directions of various scripts. All
//! line-by-line written scripts are supported, that is, arranging text into
//! lines of words (most alphabets) or symbols (pictographic) with a specific
//! direction of the lines on a page of text, while the graphemes within the
//! line have a specific direction (or reversing direction on alternating lines
//! for boustrophedonically scripts).

/// The possible directions in which the graphemes or lines flow.
///
/// `Right` is the default, as in most languages, the graphemes flow from left
/// to right in the lines.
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
    /// Return the enum as a [`&str`].
    fn as_str(&self) -> &str {
        match self {
            Direction::Left => "Left",
            Direction::Right => "Right",
            Direction::Up => "Up",
            Direction::Down => "Down",
        }
    }
}

/// The possible directions in how the text flows for both vertical and
/// horizontal directions. The first direction is the flow of lines on a page,
/// while the second direction is the flow of graphemes in a line.
///
/// `DownRight` is the default; as in most languages, the graphemes flow from
/// left to right in lines that flow downwards on a page.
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
    /// Convert the `ScriptDirection` into a pair of `Directions` for lines and
    /// graphemes.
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

    /// Obtain the line `Direction`.
    pub fn line(&self) -> Direction {
        self.directions().0
    }

    /// Obtain the grapheme `Direction`.
    pub fn grapheme(&self) -> Direction {
        self.directions().1
    }

    /// Return the enum as a [`&str`].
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

/// The possible categories for which the script can belong to.
///
/// Each script is assigned one category.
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
    /// Return the enum as a [`&str`].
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

/// Simple struct containing the script information.
///
/// A script may have multiple flow directions. Several vertical grapheme script
/// languages adopted the `DownRight` flow direction due to limitations in
/// presenting vertical languages in computer applications.
#[derive(Debug, Clone)]
pub struct ScriptData {
    pub category: Category,
    pub directions: Vec<ScriptDirection>,
    pub historic: bool,
    pub english: String,
}

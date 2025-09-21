use std::{cmp::min, iter::repeat_n};

use ratatui::style::Color;
use regex::Regex;

use crate::styles::{DARK_BLUE, LIGHT_GREEN, LIGHT_YELLOW, RED, WHITE};

pub fn question_char_to_color(char: char) -> Color {
    match char {
        'A' => RED,
        'B' => DARK_BLUE,
        'C' => LIGHT_YELLOW,
        'D' => LIGHT_GREEN,
        _ => WHITE,
    }
}
pub trait StringUtils {
    fn trim_to_n_chars(&self, n: usize) -> String;

    fn char_count(&self) -> usize;

    fn is_blank(&self) -> bool;

    fn calc_line_count(&self, avail_width: u16) -> u16;

    #[allow(unused)]
    fn errorify_msg(&self) -> String;

    #[allow(unused)]
    fn warningify_msg(&self) -> String;

    #[allow(unused)]
    fn errorify_msg_utf(&self) -> String;

    #[allow(unused)]
    fn warningify_msg_utf(&self) -> String;

    /// Returns the first character that does not match the pattern
    /// If all characters match the pattern, returns None
    fn does_not_match(&self, pattern: &str) -> Option<char>;
}

impl StringUtils for String {
    fn trim_to_n_chars(&self, n: usize) -> String {
        let dot_count: usize = 3;
        match self.chars().count() {
            len if len > n => {
                self.chars()
                    .take(n.saturating_sub(dot_count))
                    .collect::<String>()
                    + repeat_n('.', min(n, dot_count))
                        .collect::<String>()
                        .as_str()
            }
            _ => self.clone(),
        }
    }

    fn errorify_msg(&self) -> String {
        String::from("❌ ") + self
    }

    fn warningify_msg(&self) -> String {
        String::from("⚠️ ") + self
    }

    fn errorify_msg_utf(&self) -> String {
        String::from("⛌ ") + self
    }

    fn warningify_msg_utf(&self) -> String {
        String::from("⚠  ") + self
    }

    fn char_count(&self) -> usize {
        self.chars().count()
    }

    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    fn calc_line_count(&self, avail_width: u16) -> u16 {
        (self.char_count() as u16 / avail_width) + 1
    }

    fn does_not_match(&self, pattern: &str) -> Option<char> {
        let regex = Regex::new(pattern).unwrap();
        self.chars().find(|c| !regex.is_match(&c.to_string()))
    }
}

pub trait StringSliceWrapper {
    fn char_count(&self) -> usize;
    fn is_blank(&self) -> bool;

    /// Returns the first character that does not match the pattern
    /// If all characters match the pattern, returns None
    fn does_not_match(&self, pattern: &str) -> Option<char>;
}

impl StringSliceWrapper for &str {
    fn char_count(&self) -> usize {
        self.chars().count()
    }

    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }

    fn does_not_match(&self, pattern: &str) -> Option<char> {
        let regex = Regex::new(pattern).unwrap();
        self.chars().find(|c| !regex.is_match(&c.to_string()))
    }
}

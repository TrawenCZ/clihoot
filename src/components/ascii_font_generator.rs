use crate::utils::string_utils::StringUtils;

use super::Component;
use cfonts::{render, Fonts, Options};
use color_eyre::Result;
use ratatui::{prelude::*, widgets::Paragraph};

pub const BLOCK_FONT_HEIGHT: usize = 6;
pub const TINY_FONT_HEIGHT: usize = 2;

enum AsciiFont {
    Tiny,
    Block,
}

pub struct AsciiFontGenerator {
    text: String,
    height: usize,
    alignment: Alignment,
    color: Color,
    font: AsciiFont,
}

impl AsciiFontGenerator {
    #[allow(unused)]
    pub fn block(text: String, alignment: Alignment, color: Color) -> Self {
        Self {
            text: render(Options {
                text,
                font: Fonts::FontBlock,
                line_height: BLOCK_FONT_HEIGHT as u16,
                ..Options::default()
            })
            .text,
            height: BLOCK_FONT_HEIGHT,
            color,
            alignment,
            font: AsciiFont::Block,
        }
    }
    #[allow(unused)]
    pub fn tiny(text: String, alignment: Alignment, color: Color) -> Self {
        Self {
            text: render(Options {
                text,
                font: Fonts::FontTiny,
                line_height: TINY_FONT_HEIGHT as u16,
                ..Options::default()
            })
            .text,
            height: TINY_FONT_HEIGHT,
            color,
            alignment,
            font: AsciiFont::Tiny,
        }
    }

    pub fn get_width(&self) -> usize {
        match self.font {
            AsciiFont::Block => self.text.char_count() / BLOCK_FONT_HEIGHT,
            AsciiFont::Tiny => self.text.char_count() / TINY_FONT_HEIGHT,
        }
    }
}

impl Component for AsciiFontGenerator {
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [vertical_layout] =
            Layout::vertical(vec![Constraint::Length(self.height as u16)]).areas(area);
        let text_without_leading_newlines = &self.text[2..];
        let paragraph = Paragraph::new(text_without_leading_newlines)
            .alignment(self.alignment)
            .fg(self.color);

        frame.render_widget(paragraph, vertical_layout);
        Ok(())
    }
}

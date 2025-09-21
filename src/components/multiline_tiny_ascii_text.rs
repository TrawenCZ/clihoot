use color_eyre::Result;
use ratatui::{
    layout::{Alignment, Rect},
    Frame,
};
use std::cmp::min;

use crate::styles::WHITE;

use super::{
    ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
    Component,
};

pub struct MultiLineTinyAsciiText {
    text: String,
    max_lines: usize,
}

impl MultiLineTinyAsciiText {
    pub fn new(text: String, max_lines: usize) -> Self {
        Self { text, max_lines }
    }
}

impl Component for MultiLineTinyAsciiText {
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let mut curr_line_len = 0;
        let mut row_number = 0;

        let render_data = self
            .text
            .split(' ')
            .map(|word| AsciiFontGenerator::tiny(word.to_string(), Alignment::Center, WHITE))
            .fold(
                vec![vec![]] as Vec<Vec<(AsciiFontGenerator, Rect)>>,
                |mut acc, word| {
                    curr_line_len += word.get_width();
                    if curr_line_len >= area.width as usize {
                        curr_line_len = word.get_width();
                        row_number += 1;
                        acc.push(vec![]);
                        if row_number >= self.max_lines {
                            return acc;
                        }
                    }

                    let layout = Rect {
                        x: area.x + (curr_line_len - word.get_width()) as u16,
                        y: area.y
                            + min(
                                row_number as u16 * (TINY_FONT_HEIGHT as u16 + 1), // + 1 for line spacing
                                area.height.saturating_sub(1),
                            ),
                        width: word.get_width() as u16,
                        height: min(
                            TINY_FONT_HEIGHT as u16,
                            area.height
                                .saturating_sub(row_number as u16 * (TINY_FONT_HEIGHT as u16 + 1)),
                        ),
                    };

                    if let Some(last_row) = acc.last_mut() {
                        last_row.push((word, layout))
                    }
                    acc
                },
            );

        let flat_render_data: Vec<(AsciiFontGenerator, Rect)> = render_data
            .into_iter()
            .flat_map(|row| {
                let row_width: u16 = row.iter().map(|(_, layout)| layout.width).sum();
                let space_left: i32 = area.width as i32 - row_width as i32;
                let left_shift = (space_left as f32 / 2_f32).floor() as u16;

                row.into_iter()
                    .map(|(component, mut layout)| {
                        layout.x += left_shift;
                        (component, layout)
                    })
                    .collect::<Vec<(AsciiFontGenerator, Rect)>>()
            })
            .collect();

        for (mut word, word_layout) in flat_render_data {
            word.draw(frame, word_layout)?;
        }

        Ok(())
    }
}

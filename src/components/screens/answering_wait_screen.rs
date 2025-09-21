use std::time::Duration;

use color_eyre::Result;
use rand::Rng;
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, Padding, Paragraph},
};
use serde::{Deserialize, Serialize};

use crate::{
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        Component,
    },
    styles::{DARK_GRAY, LIGHT_BLUE, WHITE},
    utils::{question_constants::WAIT_SCREEN_PHRASES, timer::Timer},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringWaitScreenData {
    pub remaining_time: u16,
}

pub struct AnsweringWaitScreen {
    timer: Timer,
    phrase: &'static str,
}

impl AnsweringWaitScreen {
    pub fn new(data: AnsweringWaitScreenData) -> Self {
        let mut rng = rand::rng();
        let n: usize = rng.random_range(0..WAIT_SCREEN_PHRASES.len());
        Self {
            timer: Timer::new(Duration::new(data.remaining_time as u64, 0)),
            phrase: WAIT_SCREEN_PHRASES[n],
        }
    }
}

impl Component for AnsweringWaitScreen {
    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.timer.tick(1000);

        let [phrase_text_layout, timer_layout] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16),
            Constraint::Length(3),
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

        let mut timer_text = self.timer.formatted_time();
        if self.timer.is_done() {
            timer_text = String::from("💥💥💥 Time is up! 💥💥💥");
        }

        let timer_paragraph = Paragraph::new(timer_text)
            .centered()
            .fg(DARK_GRAY)
            .block(Block::new().bg(WHITE).padding(Padding::vertical(1)))
            .bold();

        let mut phrase_prefix =
            AsciiFontGenerator::tiny(self.phrase.to_string(), Alignment::Center, LIGHT_BLUE);

        phrase_prefix.draw(frame, phrase_text_layout);
        frame.render_widget(timer_paragraph, timer_layout);

        Ok(())
    }
}

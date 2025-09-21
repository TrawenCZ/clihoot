use std::{iter::repeat_n, time::Duration};

use color_eyre::Result;
use ratatui::{layout::Flex, prelude::*};

use crate::{
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        Component,
    },
    styles::LIGHT_BLUE,
};

#[derive(Default)]
pub struct GameStartScreen {
    dot_count: u8,
    dot_draw_delay: Duration,
}

impl GameStartScreen {
    fn update_timer(&mut self, elapsed: Duration) {
        if self.dot_draw_delay > elapsed {
            self.dot_draw_delay -= elapsed;
        } else {
            self.dot_draw_delay = Duration::ZERO;
        }
    }
    fn reset_timer(&mut self) {
        self.dot_draw_delay = Duration::from_millis(350);
    }
}

impl Component for GameStartScreen {
    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.update_timer(Duration::from_millis(16)); //assuming 16ms between frames (60 FPS)
        if self.dot_draw_delay.is_zero() {
            self.reset_timer();
            self.dot_count = (self.dot_count + 1) % 4;
        }

        let [text_layout] = Layout::vertical(vec![Constraint::Length(TINY_FONT_HEIGHT as u16)])
            .flex(Flex::Center)
            .areas(area);
        AsciiFontGenerator::tiny(
            format!(
                "Waiting for game to start{}",
                repeat_n(".", self.dot_count.into()).collect::<String>()
            )
            .to_string(),
            Alignment::Center,
            LIGHT_BLUE,
        )
        .draw(frame, text_layout);

        Ok(())
    }
}

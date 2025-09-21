use crate::styles::WHITE;

use super::Component;
use color_eyre::Result;
use ratatui::{prelude::*, widgets::*};

#[derive(Default)]
pub struct Logo {
    logo_paragraph: Paragraph<'static>,
}

impl Logo {
    pub fn new() -> Self {
        Self {
            logo_paragraph: Paragraph::new(
                r#"█ ▄▄█ ███ █ █ █ ▄ █ ▄ █▄ ▄█
█ ▀▀█ ▀▀█ █ ▄ █ ▀ █ ▀ ██ ██
                    "#,
            )
            .fg(WHITE),
        }
    }
}

impl Component for Logo {
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [horizontal_limit] = Layout::horizontal(vec![Constraint::Length(27)]).areas(area);
        let [logo_layout] = Layout::vertical([Constraint::Length(2)]).areas(horizontal_limit);

        Clear.render(logo_layout, frame.buffer_mut());
        frame.render_widget(&self.logo_paragraph, logo_layout);
        Ok(())
    }
}

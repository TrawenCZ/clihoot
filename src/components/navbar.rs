use color_eyre::Result;
use ratatui::{
    prelude::*,
    widgets::{Block, Padding},
};

use crate::{action::Action, styles::WHITE};

use super::{fps::FpsCounter, logo::Logo, Component};

#[derive(Default)]
pub struct Navbar {
    logo: Logo,
    fps_counter: FpsCounter,
}

impl Navbar {
    pub fn new(logo: Logo, fps_counter: FpsCounter) -> Self {
        Self { logo, fps_counter }
    }
}

impl Component for Navbar {
    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        self.fps_counter.update(action)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [vertical_layout] = Layout::vertical(vec![Constraint::Length(3)]).areas(area);
        let block = Block::default().padding(Padding::horizontal(1)).bg(WHITE);

        let [logo_layout, fps_counter_layout] =
            Layout::horizontal(vec![Constraint::Length(27), Constraint::Fill(1)])
                .areas(block.inner(vertical_layout));

        frame.render_widget(block, vertical_layout);
        self.logo.draw(frame, logo_layout)?;
        self.fps_counter.draw(frame, fps_counter_layout)?;
        Ok(())
    }
}

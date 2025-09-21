use std::cmp::{max, min};

use crate::styles::BLACK;

use super::{key_legend::KeyLegend, Component};
use color_eyre::Result;
use layout::Flex;
use ratatui::{prelude::*, widgets::*};

#[derive(Default)]
pub struct Modal<'a> {
    title: String,
    title_color: Color,
    body: Option<Paragraph<'a>>,
    body_height: u16,
    key_legend: KeyLegend,
    width: u16,
}

impl<'a> Modal<'a> {
    pub fn new(
        title: String,
        body: Option<Paragraph<'a>>,
        body_height: Option<u16>,
        key_legend: KeyLegend,
    ) -> Self {
        Self {
            width: max(title.len(), key_legend.get_width()) as u16,
            title_color: BLACK,
            title,
            body,
            body_height: body_height.unwrap_or(4),
            key_legend,
        }
    }

    pub fn new_styled(
        title: String,
        title_color: Color,
        body: Option<Paragraph<'a>>,
        body_height: u16,
        key_legend: KeyLegend,
        width: u16,
    ) -> Self {
        Self {
            title,
            title_color,
            body,
            body_height,
            key_legend,
            width,
        }
    }
}

impl Component for Modal<'_> {
    fn draw(&mut self, frame: &mut Frame, _area: Rect) -> Result<()> {
        let [centered_area] = Layout::vertical(vec![Constraint::Length(self.body_height)])
            .flex(Flex::Center)
            .areas(frame.area());
        let [centered_area] = Layout::horizontal(vec![Constraint::Length(self.width + 4)])
            .flex(Flex::Center)
            .areas(centered_area);
        let block = Block::bordered()
            .title_top(Line::from(self.title.as_str()))
            .title_alignment(Alignment::Center)
            .title_style(Style::default().fg(self.title_color))
            .padding(Padding::uniform(1))
            .bold()
            .black()
            .on_white();
        let [modal_bottom_area] = Layout::vertical(vec![Constraint::Length(1)])
            .flex(Flex::End)
            .areas(centered_area);

        Clear.render(
            Rect {
                width: min(centered_area.width + 4, frame.area().width),
                height: min(centered_area.height + 2, frame.area().height),
                x: max(centered_area.x - 2, 0),
                y: max(centered_area.y - 1, 0),
            },
            frame.buffer_mut(),
        );

        frame.render_widget(&block, centered_area);
        if let Some(some_body) = &self.body {
            frame.render_widget(some_body, block.inner(centered_area));
        }
        self.key_legend.draw(frame, modal_bottom_area)?;
        Ok(())
    }
}

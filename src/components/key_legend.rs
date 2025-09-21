use color_eyre::Result;
use ratatui::{
    layout::Rect,
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Clear, Widget},
    Frame,
};

use crate::styles::{BLACK, DARK_GRAY};

use super::Component;

const KEY_STYLE: Style = Style::new().fg(BLACK).bg(DARK_GRAY);
const ACTION_STYLE: Style = Style::new().fg(DARK_GRAY).bg(BLACK);

#[derive(Debug, Clone, PartialEq)]
pub struct KeyLegend {
    content: Vec<(String, String)>,
}

impl Default for KeyLegend {
    fn default() -> Self {
        Self {
            content: vec![
                ("Y".to_string(), "yes".to_string()),
                ("N".to_string(), "no".to_string()),
            ],
        }
    }
}

impl KeyLegend {
    pub fn new(content: Vec<(String, String)>) -> Self {
        Self { content }
    }

    pub fn get_width(&self) -> usize {
        self.content.iter().fold(0, |acc, (key, action)| {
            acc + key.chars().count() + action.chars().count() + 4 // 4 stands for spaces around key and action
        })
    }
}

impl Component for KeyLegend {
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let spans: Vec<Span<'_>> = self
            .content
            .iter()
            .flat_map(|(key, action)| {
                let key_span = Span::styled(format!(" {key} "), KEY_STYLE).bold();
                let action_span = Span::styled(format!(" {action} "), ACTION_STYLE);
                [key_span, action_span]
            })
            .collect();
        let line_widget = Line::from(spans).centered().bg(BLACK);
        Clear.render(area, frame.buffer_mut());
        frame.render_widget(line_widget, area);
        Ok(())
    }
}

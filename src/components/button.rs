use std::iter;

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::Rect,
    style::{Color, Stylize},
    widgets::{Block, BorderType, Borders, Padding, Paragraph, Wrap},
    Frame,
};

use crate::{
    action::Action,
    styles::{DARK_GRAY, LIGHT_BLUE, WHITE},
    traits::{focus::Focus, form_element::FormElement},
};

use super::Component;

type OnClickEventHandler = Box<dyn Fn(KeyEvent) -> Result<Option<Action>>>;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ButtonStyleKind {
    Filled,
    Outlined,
}

pub struct Button {
    label: String,
    on_click_handler: OnClickEventHandler,
    button_style_kind: ButtonStyleKind,
    bg_color: Color,
    fg_color: Color,
    focused: bool,
}

impl Button {
    pub fn new(
        label: String,
        on_click_handler: OnClickEventHandler,
        button_style_kind: ButtonStyleKind,
        bg_color: Color,
        fg_color: Option<Color>,
    ) -> Self {
        Self {
            label,
            on_click_handler,
            button_style_kind,
            bg_color,
            fg_color: fg_color.unwrap_or(if matches!(button_style_kind, ButtonStyleKind::Filled) {
                DARK_GRAY
            } else {
                WHITE
            }),
            focused: false,
        }
    }
}

impl FormElement for Button {
    fn get_label_value_pair(&self) -> (String, String) {
        (self.label.clone(), "".to_string())
    }
    fn get_value(&self) -> Option<String> {
        None
    }
}

impl Focus for Button {
    fn focus(&mut self) -> &mut dyn Focus {
        self.focused = true;
        self
    }

    fn blur(&mut self) -> &mut dyn Focus {
        self.focused = false;
        self
    }

    fn is_focused(&self) -> bool {
        self.focused
    }
}

impl Component for Button {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        match key {
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } if self.focused => (self.on_click_handler)(key),
            _ => Ok(None),
        }
    }
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let focus_block = Block::bordered()
            .border_type(BorderType::QuadrantOutside)
            .fg(LIGHT_BLUE);
        let side_border =
            Paragraph::new(iter::repeat_n("█\n", area.height as usize).collect::<String>());

        let mut block = Block::new().padding(Padding::ZERO);
        block = match &self.button_style_kind {
            ButtonStyleKind::Filled => block.bg(self.bg_color).fg(self.fg_color),

            ButtonStyleKind::Outlined => block
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::QuadrantOutside)
                .fg(self.fg_color),
        };
        let paragraph = Paragraph::new(self.label.as_str())
            .fg(self.fg_color)
            .wrap(Wrap { trim: true })
            .bold()
            .centered();

        frame.render_widget(block, area);
        if self.focused {
            frame.render_widget(&focus_block, area);
        }
        if self.focused || self.button_style_kind == ButtonStyleKind::Outlined {
            frame.render_widget(&side_border, area);
            frame.render_widget(side_border.right_aligned(), area);
        }
        frame.render_widget(paragraph, focus_block.inner(area));

        Ok(())
    }
}

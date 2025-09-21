use crate::{
    action::Action,
    styles::LIGHT_BLUE,
    traits::{focus::Focus, form_element::FormElement},
};

use super::Component;
use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{layout::Flex, prelude::*, widgets::*};
use tui_input::backend::crossterm::EventHandler;

#[derive(Default, Copy, Clone)]
pub enum InputMode {
    #[default]
    Normal,
    Editing,
}

#[derive(Default)]
pub struct Input {
    input_mode: InputMode,
    label: String,
    input: tui_input::Input,
    focused: bool,
    validation_constraint: Validation,
    error_msg_on_validation_unsatisfied: Option<String>,
}

#[derive(Default)]
pub enum Validation {
    #[default]
    None,
    Active(Box<dyn Fn(String) -> Result<String, String>>),
}

impl Input {
    pub fn new(label: String, default_value: Option<String>) -> Self {
        Self::with_validation(label, default_value, Validation::None)
    }

    pub fn with_validation(
        label: String,
        default_value: Option<String>,
        validation: Validation,
    ) -> Self {
        Self {
            input_mode: InputMode::Normal,
            label,
            input: tui_input::Input::new(default_value.unwrap_or_default()),
            focused: false,
            validation_constraint: validation,
            error_msg_on_validation_unsatisfied: None,
        }
    }

    pub fn set_to_edit_mode(&mut self) -> &mut Self {
        self.input_mode = InputMode::Editing;
        self
    }

    pub fn set_to_normal_mode(&mut self) -> &mut Self {
        self.input_mode = InputMode::Normal;
        self
    }

    pub fn get_curr_mode(&self) -> InputMode {
        self.input_mode
    }

    pub fn set_invalid(&mut self, reason: String) -> &mut Self {
        self.error_msg_on_validation_unsatisfied = Some(reason);
        self
    }

    pub fn set_valid(&mut self) -> &mut Self {
        self.error_msg_on_validation_unsatisfied = None;
        self
    }

    pub fn is_valid(&self) -> bool {
        self.error_msg_on_validation_unsatisfied.is_none()
    }
}

impl FormElement for Input {
    fn get_label_value_pair(&self) -> (String, String) {
        (self.label.to_string(), self.input.value().into())
    }

    fn get_value(&self) -> Option<String> {
        Some(self.input.value().into())
    }
}

impl Focus for Input {
    fn focus(&mut self) -> &mut dyn Focus {
        self.focused = true;
        self
    }

    fn blur(&mut self) -> &mut dyn Focus {
        self.focused = false;
        self.set_to_normal_mode();
        self
    }

    fn is_focused(&self) -> bool {
        self.focused
    }
}

impl Component for Input {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        match key {
            KeyEvent {
                code: KeyCode::Char('e'),
                ..
            } if self.focused && matches!(self.input_mode, InputMode::Normal) => {
                self.set_to_edit_mode();
            }
            KeyEvent {
                code: KeyCode::Esc, ..
            } if self.focused
                && self.is_valid()
                && matches!(self.input_mode, InputMode::Editing) =>
            {
                self.set_to_normal_mode();
            }
            key_event if matches!(self.input_mode, InputMode::Editing) => {
                self.input.handle_event(&Event::Key(key_event));
                if let Validation::Active(validation_fn) = &self.validation_constraint {
                    match validation_fn(self.input.value().to_string()) {
                        Ok(_) => self.set_valid(),
                        Err(reason) => self.set_invalid(reason),
                    };
                }
            }
            _ => {
                return Ok(None);
            }
        }
        Ok(Some(Action::Handled))
    }
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [input_layout] = Layout::default()
            .direction(Direction::Vertical)
            .constraints(vec![Constraint::Length(3)])
            .areas(area);

        let scroll = self
            .input
            .visual_scroll(area.width.saturating_sub(7) as usize);
        let input = Paragraph::new(self.input.value())
            .style(if self.focused {
                Style::default().fg(LIGHT_BLUE)
            } else {
                Style::default()
            })
            .scroll((0, scroll as u16))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.label.as_str()),
            );
        frame.render_widget(input, input_layout);
        match self.input_mode {
            InputMode::Normal =>
                // Hide the cursor. `Frame` does this by default, so we don't need to do anything here
                {}

            InputMode::Editing => {
                // Make the cursor visible and ask tui-rs to put it at the specified coordinates after rendering
                frame.set_cursor_position((
                    // Put cursor past the end of the input text
                    input_layout.x + ((self.input.visual_cursor()).max(scroll) - scroll) as u16 + 1,
                    // Move one line down, from the border to the input line
                    input_layout.y + 1,
                ))
            }
        }

        if self.focused {
            let (msg, style) = match &self.input_mode {
                InputMode::Normal => (
                    vec![
                        Span::raw("Press "),
                        Span::styled("e", Style::default().add_modifier(Modifier::BOLD)),
                        Span::raw(" to start editing"),
                    ],
                    Style::default().add_modifier(Modifier::RAPID_BLINK),
                ),
                InputMode::Editing => (
                    match &self.error_msg_on_validation_unsatisfied {
                        Some(reason) => vec![Span::styled(
                            reason,
                            Style::default()
                                .fg(Color::Red)
                                .add_modifier(Modifier::RAPID_BLINK),
                        )],
                        None => vec![
                            Span::raw("Press "),
                            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                            Span::raw(" to stop editing"),
                        ],
                    },
                    Style::default(),
                ),
            };
            let text = Text::from(Line::from(msg)).style(style);
            let help_msg_width = text.width();

            let help_message = Paragraph::new(text).right_aligned();
            let [margined_label] =
                Layout::horizontal(vec![Constraint::Length(help_msg_width as u16)])
                    .flex(layout::Flex::End)
                    .horizontal_margin(2)
                    .areas(input_layout);
            let [margined_label] =
                if (help_msg_width + self.label.chars().count() + 4) > area.width as usize {
                    Layout::vertical(vec![Constraint::Length(1)])
                        .flex(Flex::End)
                        .areas(margined_label)
                } else {
                    [margined_label]
                };
            frame.render_widget(help_message, margined_label);
        }
        Ok(())
    }
}

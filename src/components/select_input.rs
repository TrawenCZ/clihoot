use crate::{
    action::Action,
    styles::{LIGHT_BLUE, WHITE},
    traits::{focus::Focus, form_element::FormElement},
};

use super::{input::InputMode, Component};
use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{prelude::*, widgets::*};

type OnChangeEventHandler = dyn Fn(&str) -> Result<Option<Action>>;

#[derive(Default)]
pub struct SelectInput {
    label: String,
    options: Vec<String>,
    option_index: usize,
    input_mode: InputMode,
    focused: bool,
    prev_option_index: usize,
    on_change_event_handler: Option<Box<OnChangeEventHandler>>,
}

impl SelectInput {
    #[allow(unused)]
    pub fn new(
        label: String,
        options: Vec<String>,
        on_change_event_handler: Option<Box<OnChangeEventHandler>>,
    ) -> Self {
        if options.is_empty() {
            panic!("SelectInput must receive non-empty options list!");
        }

        Self {
            label,
            options,
            option_index: 0,
            input_mode: InputMode::Normal,
            focused: false,
            prev_option_index: 0,
            on_change_event_handler,
        }
    }
}

impl FormElement for SelectInput {
    fn get_label_value_pair(&self) -> (String, String) {
        (
            self.label.to_string(),
            self.options[self.option_index].to_string(),
        )
    }

    fn get_value(&self) -> Option<String> {
        Some(self.options[self.option_index].to_string())
    }
}

impl Focus for SelectInput {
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

impl Component for SelectInput {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        Ok(match self.input_mode {
            InputMode::Normal => match key {
                KeyEvent {
                    code: KeyCode::Char('e'),
                    ..
                } => {
                    self.input_mode = InputMode::Editing;
                    Some(Action::Handled)
                }
                _ => None,
            },
            InputMode::Editing => match key {
                KeyEvent {
                    code: KeyCode::Esc | KeyCode::Enter,
                    ..
                } => {
                    self.input_mode = InputMode::Normal;
                    if self.option_index != self.prev_option_index {
                        let handler_result = self
                            .on_change_event_handler
                            .as_ref()
                            .map(|handler| (handler)(self.options[self.option_index].as_str()));
                        match handler_result {
                            Some(Ok(Some(action))) => Some(action),
                            _ => Some(Action::Handled),
                        }
                    } else {
                        Some(Action::Handled)
                    }
                }
                KeyEvent {
                    code: KeyCode::Right,
                    ..
                } if self.focused => {
                    self.prev_option_index = self.option_index;
                    self.option_index = (self.option_index + 1) % self.options.len();
                    Some(Action::Handled)
                }
                KeyEvent {
                    code: KeyCode::Left,
                    ..
                } if self.focused => {
                    self.prev_option_index = self.option_index;
                    self.option_index = self
                        .option_index
                        .checked_sub(1)
                        .unwrap_or(self.options.len() - 1);
                    Some(Action::Handled)
                }
                _ => Some(Action::Handled),
            },
        })
    }
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [layout] = Layout::vertical(vec![Constraint::Length(3)]).areas(area);
        let paragraph = Paragraph::new(self.options[self.option_index].as_str())
            .fg(if self.focused { LIGHT_BLUE } else { WHITE })
            .block(
                Block::bordered()
                    .title(self.label.as_str())
                    .padding(Padding::horizontal(1)),
            );
        frame.render_widget(paragraph, layout);
        if self.focused {
            let help_msg = match self.input_mode {
                InputMode::Normal => vec![
                    Span::raw("Press "),
                    Span::styled("e", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(" to start selecting"),
                ],
                InputMode::Editing => vec![
                    Span::raw("Press "),
                    Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(" to stop selecting"),
                ],
            };

            let [margined_label_layout] = Layout::vertical(vec![Constraint::Length(1)])
                .flex(layout::Flex::End)
                .areas(layout);
            let [margined_label_layout] = Layout::horizontal(vec![Constraint::Fill(1)])
                .horizontal_margin(2)
                .areas(margined_label_layout);

            frame.render_widget(Line::from(help_msg).right_aligned(), margined_label_layout);
        }
        if matches!(self.input_mode, InputMode::Editing) {
            let [indicator_line_layout] = Layout::vertical(vec![Constraint::Length(1)])
                .vertical_margin(1)
                .areas(layout);
            let arrow_left_indicator = Paragraph::new("<").left_aligned();
            let arrow_right_indicator = Paragraph::new(">").right_aligned();
            frame.render_widget(arrow_left_indicator, indicator_line_layout);
            frame.render_widget(arrow_right_indicator, indicator_line_layout);
        }
        Ok(())
    }
}

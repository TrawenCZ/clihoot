use crate::{
    action::Action,
    traits::{focus::Focus, form_element::FormElement},
};

use super::{
    input::{Input, InputMode, Validation},
    Component,
};
use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;

pub struct NumericInput {
    input: Input,
}

impl NumericInput {
    #[allow(dead_code)]
    pub fn new(label: String, default_value: Option<usize>) -> Self {
        Self::with_validation(label, default_value, Validation::None)
    }

    pub fn with_validation(
        label: String,
        default_value: Option<usize>,
        validation: Validation,
    ) -> Self {
        Self {
            input: Input::with_validation(
                label,
                default_value.map(|val| val.to_string()),
                validation,
            ),
        }
    }
}

impl Focus for NumericInput {
    fn focus(&mut self) -> &mut dyn Focus {
        self.input.focus()
    }

    fn blur(&mut self) -> &mut dyn Focus {
        self.input.blur()
    }

    fn is_focused(&self) -> bool {
        self.input.is_focused()
    }
}

impl FormElement for NumericInput {
    fn get_label_value_pair(&self) -> (String, String) {
        self.input.get_label_value_pair()
    }

    fn get_value(&self) -> Option<String> {
        self.input.get_value()
    }
}

impl Component for NumericInput {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        match (key, self.input.get_curr_mode()) {
            (
                KeyEvent {
                    code: KeyCode::Char(character),
                    ..
                },
                InputMode::Editing,
            ) => match character {
                '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9' => {
                    self.input.handle_key_event(key)
                }
                _ => Ok(Some(Action::Handled)),
            },

            _ => self.input.handle_key_event(key),
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.input.draw(frame, area)
    }
}

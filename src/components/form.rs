use std::collections::HashMap;

use crate::{
    action::Action,
    traits::{focus::Focus, form_element::FormElement},
};

use super::Component;
use color_eyre::{eyre::eyre, Result};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;

pub trait FocusableComponent: Focus + Component + FormElement {}

impl<T: Focus + Component + FormElement> FocusableComponent for T {}

pub type CustomKeyEventHandler = Option<Box<dyn Fn(KeyCode, usize, usize) -> Option<usize>>>;
pub type Focusables = Vec<Box<dyn FocusableComponent>>;

pub struct Form {
    focusables: Focusables,
    index: usize,
    focused: bool,
    custom_key_event_handler: CustomKeyEventHandler,
    vertical_flow_enabled: bool,
}

impl Form {
    pub fn new(
        mut focusables: Focusables,
        custom_key_event_handler: CustomKeyEventHandler,
        focused_on_init: bool,
    ) -> Self {
        if let (Some(init_focusable), true) = (focusables.first_mut(), focused_on_init) {
            init_focusable.focus();
        }

        Self {
            focusables,
            index: 0,
            focused: focused_on_init,
            custom_key_event_handler,
            vertical_flow_enabled: false,
        }
    }

    pub fn new_vertical(
        mut focusables: Focusables,
        custom_key_event_handler: CustomKeyEventHandler,
        focused_on_init: bool,
    ) -> Self {
        if let (Some(init_focusable), true) = (focusables.first_mut(), focused_on_init) {
            init_focusable.focus();
        }

        Self {
            focusables,
            index: 0,
            focused: focused_on_init,
            custom_key_event_handler,
            vertical_flow_enabled: true,
        }
    }

    #[allow(unused)]
    pub fn get_values_as_vec(&self) -> Vec<String> {
        self.focusables
            .iter()
            .map(|focusable| focusable.get_value().unwrap_or_default())
            .collect()
    }

    #[allow(unused)]
    pub fn get_values(&self) -> HashMap<String, String> {
        self.focusables
            .iter()
            .map(|focusable| focusable.get_label_value_pair())
            .collect()
    }

    #[allow(unused)]
    pub fn get_value(&self, index: usize) -> Option<String> {
        self.focusables
            .get(index)
            .and_then(|focusable| focusable.get_value())
    }

    pub fn focusables_len(&self) -> usize {
        self.focusables.len()
    }

    pub fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        if !self.focused {
            return Ok(None);
        }
        if let Some(action) = self.focusables[self.index].handle_key_event(key)? {
            return Ok(Some(action));
        }
        self.focusables[self.index].blur();
        let res = if let Some(some_custom_handler) = &self.custom_key_event_handler {
            let new_index = some_custom_handler(key.code, self.focusables.len(), self.index);
            if let Some(new_index_some) = new_index {
                self.index = new_index_some;
                Some(Action::Handled)
            } else {
                None
            }
        } else {
            match (key, self.vertical_flow_enabled) {
                (
                    KeyEvent {
                        code: KeyCode::Right,
                        ..
                    },
                    _,
                )
                | (
                    KeyEvent {
                        code: KeyCode::Down,
                        ..
                    },
                    true,
                ) => {
                    self.focusables[self.index].blur();
                    self.index = (self.index + 1) % self.focusables.len();
                    self.focusables[self.index].focus();
                    Some(Action::Handled)
                }
                (
                    KeyEvent {
                        code: KeyCode::Left,
                        ..
                    },
                    _,
                )
                | (
                    KeyEvent {
                        code: KeyCode::Up, ..
                    },
                    true,
                ) => {
                    self.focusables[self.index].blur();
                    self.index = self
                        .index
                        .checked_sub(1)
                        .unwrap_or(self.focusables.len() - 1);
                    self.focusables[self.index].focus();
                    Some(Action::Handled)
                }
                _ => None,
            }
        };
        self.focusables[self.index].focus();

        Ok(res)
    }

    pub fn draw(&mut self, frame: &mut Frame, layout_rects: Vec<Rect>) -> Result<()> {
        if self.focusables.len() > layout_rects.len() {
            return Err(eyre!("Layout rects' vector length must be the same or greater than the length of Focusables vector! (focusables: '{}' vs layout_rects: '{}')", self.focusables.len(), layout_rects.len()));
        }

        for (index, focusable) in self.focusables.as_mut_slice().iter_mut().enumerate() {
            focusable.as_mut().draw(frame, layout_rects[index])?;
        }

        Ok(())
    }
}

impl Focus for Form {
    fn focus(&mut self) -> &mut dyn Focus {
        self.focused = true;
        self.focusables[self.index].focus();
        self
    }

    fn blur(&mut self) -> &mut dyn Focus {
        self.focused = false;
        self.focusables[self.index].blur();
        self
    }

    fn is_focused(&self) -> bool {
        self.focused
    }
}

use color_eyre::eyre::Result;
use ratatui::{layout::Rect, style::palette::material::WHITE, Frame};

use crate::{
    action::Action,
    components::{
        button::{Button, ButtonStyleKind},
        form::Form,
        input::{Input, Validation},
        Component,
    },
    net::message::{ClientMessage, ServerMessage},
    structs::question_list::TITLE_AND_USERNAME_AND_QUESTION_PATTERN,
    utils::string_utils::StringUtils,
};

use super::generic_single_input_screen::draw_generic_simple_screen;

pub struct UsernameScreen {
    form: Form,
    error_text: Option<String>,
}

impl UsernameScreen {
    pub fn new() -> Self {
        Self {
            form: Form::new_vertical(
                vec![
                    Box::new(Input::with_validation(
                        "Username".into(),
                        None,
                        Validation::Active(Box::new(|input| {
                            input
                                .does_not_match(TITLE_AND_USERNAME_AND_QUESTION_PATTERN)
                                .map_or(Ok(input), |c| Err(format!("Invalid character: {}", c)))
                        })),
                    )),
                    Box::new(Button::new(
                        "▶ Continue".into(),
                        Box::new(|_| Ok(Some(Action::FormSubmit))),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                ],
                None,
                true,
            ),
            error_text: None,
        }
    }

    fn on_submit(&mut self) -> Result<Option<Action>> {
        let username = self.form.get_value(0).unwrap_or_default();

        if username.is_empty() {
            return Ok(None);
        }

        Ok(Some(Action::SendClientMessage(
            ClientMessage::ClientHello { username },
        )))
    }
}

impl Default for UsernameScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for UsernameScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::FormSubmit => return self.on_submit(),
            Action::ReceivedServerMessage(ServerMessage::UsernameTaken) => {
                self.error_text = Some("Username is already taken".into());
            }
            _ => {}
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        draw_generic_simple_screen(
            frame,
            area,
            "Join a game",
            "What should we call you?",
            self.error_text.clone(),
            &mut self.form,
        )
    }
}

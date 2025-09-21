use std::net::SocketAddr;

use color_eyre::eyre::Result;
use ratatui::{layout::Rect, style::palette::material::WHITE, Frame};
use serde::{Deserialize, Serialize};

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    components::{
        button::{Button, ButtonStyleKind},
        form::Form,
        input::Input,
        Component,
    },
    structs::gamecode::Gamecode,
};

use super::{generic_single_input_screen::draw_generic_simple_screen, join_lobby::JoinLobbyData};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct JoinScreenData {
    pub error_text: Option<String>,
}

pub struct JoinScreen {
    form: Form,
    error_text: Option<String>,
}

impl JoinScreen {
    pub fn new(data: JoinScreenData) -> Self {
        Self {
            form: Form::new_vertical(
                vec![
                    Box::new(Input::new("Gamecode (or address)".into(), None)),
                    Box::new(Button::new(
                        "🔗 Join".into(),
                        Box::new(|_| Ok(Some(Action::FormSubmit))),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                ],
                None,
                true,
            ),
            error_text: data.error_text,
        }
    }

    fn on_submit(&mut self) -> Result<Option<Action>> {
        let input_data = self.form.get_value(0).unwrap_or_default();

        if let Ok(address) = input_data.trim().parse::<SocketAddr>() {
            return Ok(Some(Action::ChangeMode(
                Mode::JoinLobby,
                ModeData::JoinLobbyData(JoinLobbyData { address }),
            )));
        }

        if let Ok(address) = Gamecode::decode(&input_data) {
            return Ok(Some(Action::ChangeMode(
                Mode::JoinLobby,
                ModeData::JoinLobbyData(JoinLobbyData { address }),
            )));
        }

        Ok(Some(Action::Alert(
            "You must enter a valid socket address or gamecode".into(),
            AlertKind::Error,
        )))
    }
}

impl Component for JoinScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        if action == Action::FormSubmit {
            return self.on_submit();
        };

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        draw_generic_simple_screen(
            frame,
            area,
            "Join a game",
            "↓ Enter the join code (from your friend) below ↓",
            self.error_text.clone(),
            &mut self.form,
        )
    }
}

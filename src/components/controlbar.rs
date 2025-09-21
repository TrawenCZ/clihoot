use std::{cell::RefCell, rc::Rc};

use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    prelude::*,
    widgets::{Paragraph, Wrap},
};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    styles::YELLOW,
    utils::string_utils::StringUtils,
};

use super::{key_legend::KeyLegend, modal::Modal, Component};

#[derive(Default, Clone)]
enum ControlBarState {
    #[default]
    Steady,
    ModalTriggered(String, Option<String>, Rc<dyn Fn() -> Action>), // function (supplier) for better flexibility
}

#[derive(Default)]
pub struct ControlBar {
    state: ControlBarState,
    current_mode: Rc<RefCell<Mode>>,
}

impl ControlBar {
    pub fn new(mode: Rc<RefCell<Mode>>) -> Self {
        Self {
            current_mode: mode,
            ..Self::default()
        }
    }
}

impl Component for ControlBar {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        Ok(match self.state.clone() {
            ControlBarState::Steady => match key {
                KeyEvent {
                    code: KeyCode::Char('H') | KeyCode::Char('h'),
                    modifiers: KeyModifiers::SHIFT,
                    ..
                } => match *self.current_mode.borrow() {
                    Mode::Join
                    | Mode::Host
                    | Mode::QuestionSetCreate
                    | Mode::QuestionSetEdit
                    | Mode::FinalLeaderboard
                    | Mode::Error => Some(Action::ChangeMode(Mode::Home, ModeData::NoData)),
                    Mode::QuestionConfigure | Mode::QuestionSetOverview => {
                        self.state = ControlBarState::ModalTriggered(
                            "Are you sure you want to exit?".to_string(),
                            Some("Any unsaved changes will be lost.".to_string()),
                            Rc::new(|| Action::ChangeMode(Mode::Home, ModeData::NoData)),
                        );
                        Some(Action::Handled)
                    }
                    Mode::JoinLobby
                    | Mode::HostLobby
                    | Mode::AnsweringLeaderboard
                    | Mode::AnsweringQuizQuestion
                    | Mode::AnsweringQuizQuestionEvaluation
                    | Mode::AnsweringTrueFalseQuestion
                    | Mode::AnsweringTrueFalseQuestionEvaluation
                    | Mode::AnsweringWait
                    | Mode::Countdown
                    | Mode::Podium => {
                        self.state = ControlBarState::ModalTriggered(
                            "Are you sure you want to exit?".to_string(),
                            Some("You will be disconnected from the lobby.".to_string()),
                            Rc::new(|| Action::ChangeMode(Mode::Home, ModeData::NoData)),
                        );
                        Some(Action::Handled)
                    }
                    Mode::Home => None,
                },
                KeyEvent {
                    code: KeyCode::Char('Q') | KeyCode::Char('q'),
                    modifiers: KeyModifiers::SHIFT, // Would probably be better with CTRL, but VS Code has its bindings on combos with CTRL (and they're triggered first)
                    ..
                } => {
                    self.state = ControlBarState::ModalTriggered(
                        "Quitting already? 😭".to_string(),
                        None,
                        Rc::new(|| Action::Quit),
                    );
                    Some(Action::Handled)
                }
                _ => None,
            },
            ControlBarState::ModalTriggered(_, _, action_supplier) => match key {
                KeyEvent {
                    code: KeyCode::Char('y') | KeyCode::Char('Y'),
                    ..
                } => {
                    self.state = ControlBarState::Steady; // removes the modal
                    Some(action_supplier())
                }
                KeyEvent {
                    code: KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc,
                    ..
                } => {
                    self.state = ControlBarState::Steady;
                    Some(Action::Handled)
                }
                _ => None,
            },
        })
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        if let ControlBarState::ModalTriggered(title, body, _) = &self.state {
            let key_legend = KeyLegend::new(vec![
                ("Y".to_string(), "yes".to_string()),
                ("N".to_string(), "no".to_string()),
            ]);
            Modal::new(
                title.clone(),
                body.as_ref().map(|body| {
                    Paragraph::new(body.clone().warningify_msg_utf())
                        .fg(YELLOW)
                        .centered()
                        .wrap(Wrap { trim: true })
                }),
                body.as_ref().map(|_| 6),
                key_legend,
            )
            .draw(frame, area)?;

            return Ok(());
        }

        let mut control_bar = KeyLegend::new(
            vec![("SHIFT + Q".to_string(), "🚪🏃 quit app".to_string())]
                .into_iter()
                .chain(
                    (!matches!(*self.current_mode.borrow(), Mode::Home))
                        .then(|| ("SHIFT + H".to_string(), "🏠 home screen".to_string())),
                )
                .collect(),
        );
        control_bar.draw(frame, area)?;
        Ok(())
    }
}

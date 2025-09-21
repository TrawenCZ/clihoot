use std::net::SocketAddr;

use color_eyre::eyre::{Ok, Result};
use ratatui::{layout::Rect, Frame};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

use super::{
    answering_leaderboard_screen::{AnsweringLeaderboardScreen, AnsweringLeaderboardScreenData},
    answering_wait_screen::{AnsweringWaitScreen, AnsweringWaitScreenData},
    countdown_screen_before_question::CountdownScreen,
    game_start_screen::GameStartScreen,
    podium_screen::PodiumScreenData,
    username::UsernameScreen,
};
use crate::structs::answer::Answer;
use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{
        host_question::{get_answering_component, get_evaluation_screen_component},
        Component,
    },
    net::{
        client::Client,
        message::{ClientMessage::SendAnswer, ServerMessage},
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinLobbyData {
    pub address: SocketAddr,
}

pub struct JoinLobby {
    client: Client,
    component: Box<dyn Component>,
    last_answer: Option<Answer>,
    username: String,
}

impl JoinLobby {
    pub fn new(data: JoinLobbyData, action_tx: UnboundedSender<Action>) -> Self {
        Self {
            client: Client::new(data.address, action_tx),
            component: Box::new(UsernameScreen::new()),
            last_answer: None,
            username: String::new(), // temp value, will be set after server hello
        }
    }
}

impl JoinLobby {
    fn handle_server_message(
        &mut self,
        message: crate::net::message::ServerMessage,
    ) -> Result<Option<Action>> {
        match message {
            ServerMessage::ServerHello { username } => {
                self.username = username;
                self.component = Box::new(GameStartScreen::default());
            }

            ServerMessage::Question(question) => {
                self.last_answer = None;
                self.component = get_answering_component(&question, false);
            }

            ServerMessage::QuestionEvaluation { question } => {
                let answered_right = if let Some(last_answer) = self.last_answer.clone() {
                    question.is_correct_answer(last_answer)
                } else {
                    false
                };
                self.component = get_evaluation_screen_component(&question, answered_right, false);
            }

            ServerMessage::Leaderboard {
                leaderboard,
                is_final_results,
            } => {
                let position = leaderboard
                    .iter()
                    .position(|row| row.username == self.username)
                    .unwrap_or(0) as u16
                    + 1;

                if is_final_results {
                    return Ok(Some(Action::ChangeMode(
                        Mode::Podium,
                        ModeData::Podium(PodiumScreenData {
                            position,
                            leaderboard,
                            is_host: false,
                        }),
                    )));
                } else {
                    self.component = Box::new(AnsweringLeaderboardScreen::new(
                        AnsweringLeaderboardScreenData {
                            position,
                            leaderboard,
                            is_host: false,
                            is_after_game: false,
                        },
                    ));
                }
            }

            ServerMessage::BeforeQuestion(question_variant) => {
                self.component = Box::new(CountdownScreen::new(question_variant));
            }

            _ => {
                return self
                    .component
                    .update(Action::ReceivedServerMessage(message));
            }
        };

        Ok(None)
    }
}

impl Component for JoinLobby {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.component.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::ReceivedServerMessage(message) => {
                return self.handle_server_message(message);
            }

            Action::SendClientMessage(message) => {
                self.client.send(message)?;
            }

            Action::SendAnswer {
                answer,
                remaining_time,
            } => {
                self.last_answer = Some(answer.clone());
                self.client.send(SendAnswer(answer)).ok();
                self.component = Box::new(AnsweringWaitScreen::new(AnsweringWaitScreenData {
                    remaining_time: remaining_time.as_secs() as u16,
                }));
            }

            _ => {
                return self.component.update(action);
            }
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.component.draw(frame, area)?;
        Ok(())
    }
}

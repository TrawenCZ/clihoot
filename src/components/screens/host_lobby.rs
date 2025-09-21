use std::net::SocketAddr;

use color_eyre::eyre::Result;
use ratatui::{layout::Rect, Frame};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{host_question::HostQuestion, Component},
    net::{
        message::{ClientMessage, ServerMessage},
        server::Server,
    },
    structs::{players::Players, question_list::QuestionList},
};

use super::{
    answering_leaderboard_screen::{AnsweringLeaderboardScreen, AnsweringLeaderboardScreenData},
    host_lobby_user_list::HostLobbyUserList,
    podium_screen::PodiumScreenData,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostLobbyData {
    pub port: String,
    pub question_list: QuestionList,
}

#[allow(dead_code)]
pub struct HostLobby {
    players: Players,
    server: Server,
    component: Box<dyn Component>,
    current_question_index: usize,
    question_list: QuestionList,
    action_tx: UnboundedSender<Action>,
    port: String,
}

impl HostLobby {
    pub fn new(data: HostLobbyData, action_tx: UnboundedSender<Action>) -> Self {
        let players = Players::default();
        Self {
            players,
            server: Server::new(data.port.clone(), action_tx.clone()),
            component: Box::new(HostLobbyUserList::new(data.port.clone())),
            current_question_index: 0,
            question_list: data.question_list,
            action_tx,
            port: data.port,
        }
    }

    fn handle_player_connect(&mut self, username: String, addr: SocketAddr) {
        self.players.add_player(addr, username.clone());

        self.server
            .send(ServerMessage::ServerHello { username }, addr)
            .ok();

        self.component
            .update(Action::UpdatePlayers(self.players.usernames().clone()))
            .ok();
    }

    fn handle_player_disconnect(&mut self, addr: SocketAddr) {
        self.players.remove_player(&addr);

        self.component
            .update(Action::UpdatePlayers(self.players.usernames().clone()))
            .ok();
    }

    fn handle_client_hello(&mut self, username: String, from: SocketAddr) {
        match self.players.is_username_available(&username) {
            true => {
                self.handle_player_connect(username, from);
            }
            false => {
                self.server.send(ServerMessage::UsernameTaken, from).ok();
            }
        }
    }

    fn handle_client_message(
        &mut self,
        message: ClientMessage,
        from: SocketAddr,
    ) -> Result<Option<Action>> {
        match message {
            ClientMessage::ClientHello { username } => {
                self.handle_client_hello(username, from);
            }

            ClientMessage::Disconnect => {
                self.handle_player_disconnect(from);
            }

            ClientMessage::SendAnswer(_) => {
                self.component
                    .update(Action::ReceivedClientMessage { message, from })?;
            }
        }
        Ok(None)
    }

    fn handle_next_question(&mut self) -> Result<Option<Action>> {
        if let Some(question) = self
            .question_list
            .questions
            .get(self.current_question_index)
        {
            self.players.reset_last_points();

            self.component = Box::new(HostQuestion::new(
                question.clone(),
                self.current_question_index,
                self.players.player_count(),
                self.action_tx.clone(),
            ));

            self.current_question_index += 1;
        }

        Ok(None)
    }

    fn show_leaderboard(&mut self) {
        let position: u16 = 3;
        let leaderboard_data = self.players.get_leaderboard_data();
        let is_last_question = self.current_question_index == self.question_list.questions.len();

        // send leaderboard to clients
        self.action_tx
            .send(Action::SendServerMessage(ServerMessage::Leaderboard {
                leaderboard: leaderboard_data.clone(),
                is_final_results: is_last_question,
            }))
            .ok();

        // show leaderboard on host
        if is_last_question {
            self.action_tx
                .send(Action::ChangeMode(
                    Mode::Podium,
                    ModeData::Podium(PodiumScreenData {
                        leaderboard: leaderboard_data,
                        is_host: true,
                        position: 0,
                    }),
                ))
                .ok();
        } else {
            self.component = Box::new(AnsweringLeaderboardScreen::new(
                AnsweringLeaderboardScreenData {
                    position,
                    leaderboard: leaderboard_data.clone(),
                    is_host: true,
                    is_after_game: false,
                },
            ));
        }
    }
}

impl Component for HostLobby {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.component.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::ReceivedClientMessage { message, from } => {
                return self.handle_client_message(message, from);
            }

            Action::StartGame => {
                return self.handle_next_question();
            }

            Action::NextQuestion => {
                return self.handle_next_question();
            }

            Action::ShowLeaderBoard => {
                self.show_leaderboard();
            }

            Action::AddPoints { addr, points } => {
                self.players.add_points(&addr, points);
            }

            Action::SendServerMessage(message) => {
                self.server.broadcast(message.clone()).ok();
            }
            _ => {
                return self.component.update(action);
            }
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.component.draw(frame, area)
    }
}

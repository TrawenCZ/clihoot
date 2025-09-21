use std::{net::SocketAddr, time::Duration};

use serde::{Deserialize, Serialize};
use strum::Display;

use crate::structs::answer::Answer;
use crate::{
    app::{Mode, ModeData},
    net::message::{ClientMessage, ServerMessage},
};

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum AlertKind {
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum Action {
    Tick,
    Render,
    Resize(u16, u16),
    Suspend,
    Resume,
    Quit,
    ClearScreen,
    Error(String),
    Help,
    Handled,
    ChangeMode(Mode, ModeData),
    FormSubmit,
    FormSubmitWithId(u8),
    Alert(String, AlertKind),
    ReceivedServerMessage(ServerMessage),
    ReceivedClientMessage {
        message: ClientMessage,
        from: SocketAddr,
    },
    SendServerMessage(ServerMessage),
    SendClientMessage(ClientMessage),
    UpdatePlayers(Vec<String>),
    StartGame,
    StartQuestion, // start question after the before-question countdown ends
    ChooseAnswer {
        answer_index: usize,
    },
    ToggleAnswer {
        answer_index: usize,
    },
    SendAnswer {
        answer: Answer,
        remaining_time: Duration,
    },
    ShowCorrectAnswers {
        question_index: usize,
    },
    ShowLeaderBoard,
    NextQuestion,
    AddPoints {
        addr: SocketAddr,
        points: u16,
    },
}

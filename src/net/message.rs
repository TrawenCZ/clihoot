use serde::{Deserialize, Serialize};
use strum::Display;

use crate::structs::answer::Answer;
use crate::structs::{
    partial_question_list::{QuestionVariant, RedactedQuestionType},
    players::Leaderboard,
    question_list::QuestionType,
};

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum ServerMessage {
    ServerHello {
        username: String,
    },
    UsernameTaken,
    Leaderboard {
        leaderboard: Leaderboard,
        is_final_results: bool,
    },

    BeforeQuestion(QuestionVariant),
    Question(RedactedQuestionType),
    QuestionEvaluation {
        question: QuestionType,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
pub enum ClientMessage {
    ClientHello { username: String },
    Disconnect,
    SendAnswer(Answer),
}

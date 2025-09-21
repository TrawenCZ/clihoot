use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

use tokio::{sync::mpsc::UnboundedSender, task};

use super::{
    screens::{
        answering_quiz_question_evaluation_screen::{
            AnsweringQuizQuestionEvaluationScreen, AnsweringQuizQuestionEvaluationScreenData,
        },
        answering_quiz_question_screen::{
            AnsweringQuizQuestionScreen, AnsweringQuizQuestionScreenData,
        },
        answering_true_false_evaluation_screen::{
            AnsweringTrueFalseQuestionEvaluationScreen,
            AnsweringTrueFalseQuestionEvaluationScreenData,
        },
        answering_true_false_screen::{AnsweringTrueFalseScreen, AnsweringTrueFalseScreenData},
        countdown_screen_before_question::CountdownScreen,
    },
    Component,
};
use crate::structs::answer::Answer;
use crate::{
    action::Action,
    net::message::{ClientMessage, ServerMessage},
    structs::{
        partial_question_list::{QuestionVariant, RedactedQuestionType},
        question_list::QuestionType,
    },
    utils::{points::points_eval, question_constants::QUESTION_COUNTDOWN_TIME_SECONDS},
};

pub fn get_answering_component(
    redacted_question: &RedactedQuestionType,
    is_host: bool,
) -> Box<dyn Component> {
    match redacted_question {
        RedactedQuestionType::Quiz(question) => {
            let screen_data = AnsweringQuizQuestionScreenData {
                question: question.clone(),
                is_host,
            };
            Box::new(AnsweringQuizQuestionScreen::new(screen_data))
        }
        RedactedQuestionType::TrueFalse(question) => {
            let screen_data = AnsweringTrueFalseScreenData {
                question: question.clone(),
                is_host,
            };
            Box::new(AnsweringTrueFalseScreen::new(screen_data))
        }
    }
}

pub fn get_evaluation_screen_component(
    question: &QuestionType,
    answered_right: bool,
    is_host: bool,
) -> Box<dyn Component> {
    match question {
        QuestionType::Quiz(question) => {
            let screen_data = AnsweringQuizQuestionEvaluationScreenData {
                question: question.question.clone(),
                answers: question.answers.clone(),
                answered_right,
                is_host,
            };
            Box::new(AnsweringQuizQuestionEvaluationScreen::new(screen_data))
        }
        QuestionType::TrueFalse(question) => {
            let screen_data = AnsweringTrueFalseQuestionEvaluationScreenData {
                question: question.question.clone(),
                correct_answer: question.correct_answer,
                answered_right,
                is_host,
            };
            Box::new(AnsweringTrueFalseQuestionEvaluationScreen::new(screen_data))
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
enum Step {
    Answering,
    ShowCorrectAnswers,
}

#[allow(dead_code)]
pub struct HostQuestion {
    question: QuestionType,
    question_index: usize,
    step: Step,
    number_of_players: usize,
    component: Box<dyn Component>,
    action_tx: UnboundedSender<Action>,
    start_time: Instant,
    users_with_answer: Vec<SocketAddr>, // users that had already answered
}

impl HostQuestion {
    pub fn new(
        question: QuestionType,
        question_index: usize,
        number_of_players: usize,
        action_tx: UnboundedSender<Action>,
    ) -> Self {
        let question_variant: QuestionVariant = (&question).into();
        // start question countdown
        // send the information that the question is about to start to the clients
        action_tx
            .send(Action::SendServerMessage(ServerMessage::BeforeQuestion(
                question_variant.clone(),
            )))
            .ok();

        // dispatch the action to start the question after the countdown ends
        {
            let action_tx = action_tx.clone();
            task::spawn(async move {
                tokio::time::sleep(Duration::from_secs(QUESTION_COUNTDOWN_TIME_SECONDS)).await;
                action_tx.send(Action::StartQuestion).ok();
            });
        }

        Self {
            question,
            question_index,
            step: Step::Answering,
            number_of_players,
            component: Box::new(CountdownScreen::new(question_variant)),
            action_tx,
            start_time: Instant::now(),
            users_with_answer: Vec::new(),
        }
    }

    fn handle_start_question(&mut self) {
        self.start_time = Instant::now();

        let sleep_time = self.question.get_time_to_answer() as u64;
        {
            let action_tx = self.action_tx.clone();
            let question_index = self.question_index;
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(sleep_time)).await;
                action_tx
                    .send(Action::ShowCorrectAnswers { question_index })
                    .ok();
            });
        }

        // get question without correct answers
        let redacted_question: RedactedQuestionType = self.question.clone().into();

        self.component = get_answering_component(&redacted_question, true);

        // send the question data to the clients
        self.action_tx
            .send(Action::SendServerMessage(ServerMessage::Question(
                redacted_question.clone(),
            )))
            .ok();
    }

    fn show_correct_answers(&mut self) {
        send_correct_answers_to_clients(&self.question, &self.action_tx);
        self.step = Step::ShowCorrectAnswers;
        self.component = get_evaluation_screen_component(&self.question, false, true);
    }

    fn handle_client_answer(&mut self, answer: Answer, from: SocketAddr) {
        if self.users_with_answer.contains(&from) {
            return;
        }
        self.users_with_answer.push(from);

        let points = if self.question.is_correct_answer(answer) {
            points_eval(
                self.question.get_time_to_answer(),
                self.start_time.elapsed().as_secs_f64(),
            )
        } else {
            0
        };

        if self.users_with_answer.len() == self.number_of_players {
            self.action_tx
                .send(Action::ShowCorrectAnswers {
                    question_index: self.question_index,
                })
                .ok();
        }

        self.action_tx
            .send(Action::AddPoints {
                addr: from,
                points: points as u16,
            })
            .ok();
    }
}

impl Component for HostQuestion {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> color_eyre::eyre::Result<Option<Action>> {
        self.component.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> color_eyre::eyre::Result<Option<Action>> {
        match action {
            Action::ShowCorrectAnswers { question_index }
                if question_index == self.question_index && self.step == Step::Answering =>
            {
                self.show_correct_answers();
            }

            Action::StartQuestion => {
                self.handle_start_question();
            }

            // handle client answers
            Action::ReceivedClientMessage { message, from } => {
                if let ClientMessage::SendAnswer(answer) = message {
                    self.handle_client_answer(answer, from);
                }
            }

            _ => {
                return self.component.update(action);
            }
        };
        Ok(None)
    }

    fn draw(
        &mut self,
        frame: &mut ratatui::Frame,
        area: ratatui::prelude::Rect,
    ) -> color_eyre::eyre::Result<()> {
        self.component.draw(frame, area)
    }
}

fn send_correct_answers_to_clients(question: &QuestionType, action_tx: &UnboundedSender<Action>) {
    action_tx
        .send(Action::SendServerMessage(
            ServerMessage::QuestionEvaluation {
                question: question.clone(),
            },
        ))
        .ok();
}

use crate::structs::question_list::{QuizQuestion, TrueOrFalseQuestion};
use serde::{Deserialize, Serialize};

use super::question_list::QuestionType;

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub enum Answer {
    TrueFalse(bool),
    QuizSingleChoice(usize),
    QuizMultipleChoice(Vec<usize>),
}

impl QuizQuestion {
    pub fn is_correct_answer(&self, answer: Answer) -> bool {
        match (self.multi_select_mode, answer) {
            (true, Answer::QuizMultipleChoice(mut indices)) => {
                let mut correct_indices: Vec<usize> = self
                    .answers
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (_, correct))| if *correct { Some(i) } else { None })
                    .collect();
                indices.sort_unstable();
                correct_indices.sort_unstable();
                indices == correct_indices
            }
            (false, Answer::QuizSingleChoice(idx)) => {
                self.answers.get(idx).is_some_and(|(_, correct)| *correct)
            }
            _ => false,
        }
    }
}

impl TrueOrFalseQuestion {
    pub fn is_correct_answer(&self, answer: Answer) -> bool {
        if let Answer::TrueFalse(answer) = answer {
            answer == self.correct_answer
        } else {
            false
        }
    }
}

impl QuestionType {
    pub fn is_correct_answer(&self, answer: Answer) -> bool {
        match self {
            Self::Quiz(question) => question.is_correct_answer(answer),
            Self::TrueFalse(question) => question.is_correct_answer(answer),
        }
    }
}

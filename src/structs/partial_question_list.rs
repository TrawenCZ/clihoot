use serde::{Deserialize, Serialize};

use super::question_list::{QuestionType, QuizQuestion, TrueOrFalseQuestion};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringQuizQuestionScreenData {
    pub question: String,
    pub answers: Vec<String>,
    pub time_to_answer: u16,
    pub is_host: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringTrueFalseScreenData {
    pub question: String,
    pub time_to_answer: u16,
    pub is_host: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub enum AnsweringQuestionType {
    TrueFalse(AnsweringTrueFalseScreenData),
    Quiz(AnsweringQuizQuestionScreenData),
}

// quiz question without the correct answers
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedQuizQuestion {
    pub question: String,
    pub answers: Vec<String>,
    pub multi_select_mode: bool,
    pub time_to_answer: u8,
}

impl From<QuizQuestion> for RedactedQuizQuestion {
    fn from(
        QuizQuestion {
            question,
            answers,
            time_to_answer,
            multi_select_mode,
        }: QuizQuestion,
    ) -> Self {
        Self {
            question,
            answers: answers.into_iter().map(|(answer, _)| answer).collect(),
            multi_select_mode,
            time_to_answer,
        }
    }
}

// true/false question without the correct answer
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedTrueOrFalseQuestion {
    pub question: String,
    pub time_to_answer: u8,
}

impl From<TrueOrFalseQuestion> for RedactedTrueOrFalseQuestion {
    fn from(true_or_false_question: TrueOrFalseQuestion) -> Self {
        Self {
            question: true_or_false_question.question,
            time_to_answer: true_or_false_question.time_to_answer,
        }
    }
}

// question type without the correct answers
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedactedQuestionType {
    TrueFalse(RedactedTrueOrFalseQuestion),
    Quiz(RedactedQuizQuestion),
}

impl From<QuestionType> for RedactedQuestionType {
    fn from(question_type: QuestionType) -> Self {
        match question_type {
            QuestionType::TrueFalse(true_or_false) => {
                RedactedQuestionType::TrueFalse(true_or_false.into())
            }
            QuestionType::Quiz(quiz) => RedactedQuestionType::Quiz(quiz.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestionVariant {
    TrueFalse,
    QuizSingleChoice,
    QuizMultipleChoice,
}

impl From<&QuestionType> for QuestionVariant {
    fn from(question_type: &QuestionType) -> Self {
        match question_type {
            QuestionType::TrueFalse(_) => QuestionVariant::TrueFalse,
            QuestionType::Quiz(question) => {
                if question.multi_select_mode {
                    QuestionVariant::QuizMultipleChoice
                } else {
                    QuestionVariant::QuizSingleChoice
                }
            }
        }
    }
}

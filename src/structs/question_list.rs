use crate::utils::string_utils::StringSliceWrapper;
use serde::de::Error as DeError;
use serde::ser::Error as SerError;
use serde::ser::SerializeStruct;
use serde::Serializer;
use serde::{Deserialize, Serialize};
use std::fmt;

// Constants
// rules are based on the https://support.kahoot.com/hc/en-us/articles/115002308428-Kahoot-question-types
pub const DEFAULT_TIME_TO_ANSWER: u8 = 30;
pub const TITLE_LENGTH_LIMIT: usize = 120;
pub const QUESTION_LENGTH_LIMIT: usize = 120;
pub const ANSWER_LENGTH_LIMIT: usize = 75;
pub const MIN_TIME_TO_ANSWER: u8 = 5;
pub const MAX_TIME_TO_ANSWER: u8 = 4 * 60;
pub const TITLE_AND_USERNAME_AND_QUESTION_PATTERN: &str = r#"[a-zA-Z\d,\.\?!\-_\s\'\+\/:=%]"#;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct QuizQuestion {
    #[serde(deserialize_with = "question_deserializer")]
    pub question: String,

    #[serde(deserialize_with = "answers_deserializer")]
    pub answers: Vec<(String, bool)>,

    #[serde(deserialize_with = "time_to_answer_deserializer")]
    pub time_to_answer: u8,

    pub multi_select_mode: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct TrueOrFalseQuestion {
    #[serde(deserialize_with = "question_deserializer")]
    pub question: String,
    pub correct_answer: bool,
    #[serde(deserialize_with = "time_to_answer_deserializer")]
    pub time_to_answer: u8,
}

// for polymorphism
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum QuestionType {
    TrueFalse(TrueOrFalseQuestion),
    Quiz(QuizQuestion),
}

impl QuestionType {
    pub fn get_time_to_answer(&self) -> u8 {
        match self {
            Self::TrueFalse(true_or_false) => true_or_false.time_to_answer,
            Self::Quiz(quiz) => quiz.time_to_answer,
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct QuestionList {
    #[serde(deserialize_with = "title_deserializer")]
    pub title: String,
    #[serde(deserialize_with = "questions_deserializer")]
    pub questions: Vec<QuestionType>,
}

pub enum TextType {
    Question,
    Answer,
    Title,
}

impl TextType {
    #[inline]
    pub fn text_type(&self) -> usize {
        match self {
            Self::Question => QUESTION_LENGTH_LIMIT,
            Self::Answer => ANSWER_LENGTH_LIMIT,
            Self::Title => TITLE_LENGTH_LIMIT,
        }
    }
}

impl fmt::Display for TextType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Question => write!(f, "Question"),
            Self::Answer => write!(f, "Answer"),
            Self::Title => write!(f, "Title"),
        }
    }
}

impl Default for QuestionList {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestionList {
    #[inline]
    pub fn new() -> Self {
        Self {
            title: String::new(),
            questions: Vec::new(),
        }
    }

    #[inline]
    pub fn set_title(&mut self, title: &str) -> Result<&mut Self, String> {
        check_text(title, TextType::Title)?;
        self.title = title.to_string();
        Ok(self)
    }

    #[inline]
    pub fn add_question(&mut self, question: QuestionType) -> &mut Self {
        self.questions.push(question);
        self
    }

    #[inline]
    #[allow(unused)]
    pub fn remove_question(&mut self, index: usize) -> &mut Self {
        self.questions.remove(index);
        self
    }

    #[inline]
    #[allow(unused)]
    pub fn edit_question(&mut self, index: usize, question: QuestionType) -> &mut Self {
        self.questions[index] = question;
        self
    }
}

// Implementations for Question Types
impl Default for QuizQuestion {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl QuizQuestion {
    #[inline]
    pub fn new() -> Self {
        Self {
            question: String::new(),
            answers: Vec::new(),
            time_to_answer: DEFAULT_TIME_TO_ANSWER,
            multi_select_mode: false,
        }
    }

    #[inline]
    pub fn set_question(&mut self, question: &str) -> Result<&mut Self, String> {
        check_text(question, TextType::Question)?;
        self.question = question.to_string();
        Ok(self)
    }

    #[inline]
    pub fn add_answer(&mut self, answer: &str, is_correct: bool) -> Result<&mut Self, String> {
        check_text(answer, TextType::Answer)?;
        self.answers.push((answer.to_string(), is_correct));
        Ok(self)
    }

    #[allow(unused)]
    #[inline]
    pub fn edit_answer(
        &mut self,
        index: usize,
        answer: &str,
        is_correct: bool,
    ) -> Result<&mut Self, String> {
        check_text(answer, TextType::Answer)?;
        self.answers[index] = (answer.to_string(), is_correct);
        Ok(self)
    }

    #[allow(unused)]
    #[inline]
    pub fn remove_answer(&mut self, index: usize) -> &mut Self {
        self.answers.remove(index);
        self
    }

    #[inline]
    pub fn set_time_to_answer(&mut self, time_to_answer: u8) -> Result<&mut Self, String> {
        check_time_to_answer(time_to_answer)?;
        self.time_to_answer = time_to_answer;
        Ok(self)
    }

    #[allow(unused)]
    #[inline]
    pub fn set_multi_select_mode(&mut self, multi_select_mode: bool) -> &mut Self {
        self.multi_select_mode = multi_select_mode;
        self
    }
}

impl Default for TrueOrFalseQuestion {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl TrueOrFalseQuestion {
    #[inline]
    pub fn new() -> Self {
        Self {
            question: String::new(),
            correct_answer: false,
            time_to_answer: DEFAULT_TIME_TO_ANSWER,
        }
    }

    #[inline]
    pub fn set_question(&mut self, question: &str) -> Result<&mut Self, String> {
        check_text(question, TextType::Question)?;
        self.question = question.to_string();
        Ok(self)
    }

    #[inline]
    pub fn set_correct_answer(&mut self, correct_answer: bool) -> &mut Self {
        self.correct_answer = correct_answer;
        self
    }

    #[inline]
    pub fn set_time_to_answer(&mut self, time_to_answer: u8) -> Result<&mut Self, String> {
        check_time_to_answer(time_to_answer)?;
        self.time_to_answer = time_to_answer;
        Ok(self)
    }
}

impl Serialize for TrueOrFalseQuestion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_text(&self.question, TextType::Question).map_err(S::Error::custom)?;
        check_time_to_answer(self.time_to_answer).map_err(S::Error::custom)?;
        let mut true_or_false_question_field =
            serializer.serialize_struct("TrueOrFalseQuestion", 3)?;
        true_or_false_question_field.serialize_field("question", &self.question)?;
        true_or_false_question_field.serialize_field("correct_answer", &self.correct_answer)?;
        true_or_false_question_field.serialize_field("time_to_answer", &self.time_to_answer)?;
        true_or_false_question_field.end()
    }
}

impl Serialize for QuizQuestion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_text(&self.question, TextType::Question).map_err(S::Error::custom)?;
        check_time_to_answer(self.time_to_answer).map_err(S::Error::custom)?;
        // can only be 4 answers
        if self.answers.len() != 4 {
            return Err(S::Error::custom(
                "Number of answers must be four for a quiz question",
            ));
        }

        let at_least_one_correct_answer = self
            .answers
            .iter()
            .map(|(answer, correct)| {
                if let Err(e) = check_text(answer, TextType::Answer) {
                    return Err(S::Error::custom(e));
                }
                Ok(correct)
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .any(|&correct| correct);

        if !at_least_one_correct_answer {
            return Err(S::Error::custom(
                "At least one correct answer must be provided",
            ));
        }
        let mut quiz_question_field = serializer.serialize_struct("QuizQuestion", 4)?;
        quiz_question_field.serialize_field("question", &self.question)?;
        quiz_question_field.serialize_field("answers", &self.answers)?;
        quiz_question_field.serialize_field("time_to_answer", &self.time_to_answer)?;
        quiz_question_field.serialize_field("multi_select_mode", &self.multi_select_mode)?;
        quiz_question_field.end()
    }
}

impl Serialize for QuestionList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        check_text(&self.title, TextType::Title).map_err(S::Error::custom)?;
        if self.questions.is_empty() {
            return Err(S::Error::custom("At least one question must be provided"));
        }
        let mut question_list_field = serializer.serialize_struct("QuestionList", 2)?;
        question_list_field.serialize_field("title", &self.title)?;
        question_list_field.serialize_field("questions", &self.questions)?;
        question_list_field.end()
    }
}

impl QuestionType {
    #[allow(unused)]
    pub fn as_quiz_question(&self) -> Option<&QuizQuestion> {
        if let QuestionType::Quiz(ref quiz) = *self {
            return Some(quiz);
        }
        None
    }

    #[allow(unused)]
    pub fn as_true_or_false_question(&self) -> Option<&TrueOrFalseQuestion> {
        if let QuestionType::TrueFalse(ref true_or_false) = *self {
            return Some(true_or_false);
        }
        None
    }
}

fn check_text(text: &str, text_type: TextType) -> Result<(), String> {
    if matches!(text_type, TextType::Title | TextType::Question) {
        if let Some(c) = text.does_not_match(TITLE_AND_USERNAME_AND_QUESTION_PATTERN) {
            return Err(format!(
                "{} text contains an invalid character: '{}'",
                text_type, c
            ));
        }
    }
    if text.is_blank() {
        return Err(format!("{} text must not be empty", text_type));
    }
    if text.char_count() > text_type.text_type() {
        return Err(format!(
            "{} text length of {} characters exceeds the limit of {} characters",
            text_type,
            text.char_count(),
            text_type.text_type()
        ));
    }
    Ok(())
}

fn check_time_to_answer(time_to_answer: u8) -> Result<(), String> {
    if !(MIN_TIME_TO_ANSWER..=MAX_TIME_TO_ANSWER).contains(&time_to_answer) {
        return Err(format!(
            "Time to answer must be between {} and {} seconds, while {} was provided",
            MIN_TIME_TO_ANSWER, MAX_TIME_TO_ANSWER, time_to_answer
        ));
    }
    Ok(())
}

// Custom Deserializers
fn question_deserializer<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let question = String::deserialize(deserializer)?;
    check_text(&question, TextType::Question).map_err(D::Error::custom)?;
    Ok(question)
}

fn answers_deserializer<'de, D>(deserializer: D) -> Result<Vec<(String, bool)>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let answers = Vec::<(String, bool)>::deserialize(deserializer)?;
    if answers.len() != 4 {
        return Err(D::Error::custom(
            "Number of answers must be four for a quiz question",
        ));
    }

    let at_least_one_correct_answer = answers
        .iter()
        .map(|(answer, correct)| {
            if let Err(e) = check_text(answer, TextType::Answer) {
                return Err(D::Error::custom(e));
            }
            Ok(correct)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .any(|&correct| correct);

    if !at_least_one_correct_answer {
        return Err(D::Error::custom(
            "At least one correct answer must be provided",
        ));
    }
    Ok(answers)
}

fn time_to_answer_deserializer<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let time_to_answer = u8::deserialize(deserializer)?;
    check_time_to_answer(time_to_answer).map_err(D::Error::custom)?;
    Ok(time_to_answer)
}

fn title_deserializer<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let title = String::deserialize(deserializer)?;
    check_text(&title, TextType::Title).map_err(D::Error::custom)?;
    Ok(title)
}

fn questions_deserializer<'de, D>(deserializer: D) -> Result<Vec<QuestionType>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let questions = Vec::<QuestionType>::deserialize(deserializer)?;
    if questions.is_empty() {
        return Err(D::Error::custom("At least one question must be provided"));
    }
    Ok(questions)
}

#[cfg(test)]
mod test {
    use std::fmt::Display;

    use super::{
        QuizQuestion, TrueOrFalseQuestion, ANSWER_LENGTH_LIMIT, MAX_TIME_TO_ANSWER,
        MIN_TIME_TO_ANSWER, QUESTION_LENGTH_LIMIT,
    };
    // QUESTION LIST TESTS
    #[test]
    fn title_of_question_list_exceeds_length_limit() {
        let result_with_error = super::QuestionList::new()
            .set_title(&"a".repeat(QUESTION_LENGTH_LIMIT + 1))
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Title text length of 121 characters exceeds the limit of 120 characters"
        );
    }

    #[test]
    fn title_of_question_list_is_empty() {
        let result_with_error = super::QuestionList::new().set_title("").cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Title text must not be empty"
        );
    }

    #[test]
    fn title_of_question_list_has_invalid_chars() {
        let result_with_error = super::QuestionList::new().set_title("my title>").cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Title text contains an invalid character: '>'"
        );
    }

    // QUIZ QUESTIONS TESTS
    #[test]
    fn text_of_quiz_question_exceeds_length_limit() {
        let result_with_error = QuizQuestion::new()
            .set_question(&"a".repeat(QUESTION_LENGTH_LIMIT + 1))
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text length of 121 characters exceeds the limit of 120 characters"
        );
    }

    #[test]
    fn text_of_quiz_question_is_empty() {
        let result_with_error = QuizQuestion::new().set_question("").cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text must not be empty"
        );
    }

    #[test]
    fn text_of_quiz_question_has_invalid_chars() {
        let result_with_error = QuizQuestion::new()
            .set_question("What is the capital of France>")
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text contains an invalid character: '>'"
        );
    }

    #[test]
    fn adding_answer_to_the_quiz_question_exceeds_text_type() {
        let result_with_error = QuizQuestion::new()
            .add_answer(&"a".repeat(ANSWER_LENGTH_LIMIT + 1), true)
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Answer text length of 76 characters exceeds the limit of 75 characters"
        );
    }

    #[test]
    fn adding_answer_to_the_quiz_question_is_empty() {
        let result_with_error = QuizQuestion::new().add_answer("", true).cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Answer text must not be empty"
        );
    }

    #[test]
    fn editing_answer_to_the_quiz_question_exceeds_text_type() {
        let mut question = QuizQuestion::new()
            .add_answer(&"a".repeat(ANSWER_LENGTH_LIMIT), true)
            .unwrap()
            .clone();

        let result_with_error =
            question.edit_answer(0, &"a".repeat(ANSWER_LENGTH_LIMIT + 1), false);
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Answer text length of 76 characters exceeds the limit of 75 characters"
        );
    }

    #[test]
    fn editing_answer_to_the_quiz_question_is_empty() {
        let mut question = QuizQuestion::new()
            .add_answer(&"a".repeat(ANSWER_LENGTH_LIMIT), true)
            .unwrap()
            .clone();

        let result_with_error = question.edit_answer(0, "", false);
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Answer text must not be empty"
        );
    }

    #[test]
    fn time_limit_for_quiz_question_exceeds_upper_bound_limit() {
        let result_with_error = QuizQuestion::new()
            .set_time_to_answer(MAX_TIME_TO_ANSWER + 1)
            .cloned();

        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Time to answer must be between 5 and 240 seconds, while 241 was provided"
        );
    }

    #[test]
    fn time_limit_for_quiz_question_subceeds_lower_bound_limit() {
        let result_with_error = QuizQuestion::new()
            .set_time_to_answer(MIN_TIME_TO_ANSWER - 1)
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Time to answer must be between 5 and 240 seconds, while 4 was provided"
        );
    }

    // TRUE OR FALSE QUESTIONS TESTS
    #[test]
    fn text_of_true_or_false_question_exceeds_length_limit() {
        let result_with_error = TrueOrFalseQuestion::new()
            .set_question(&"a".repeat(QUESTION_LENGTH_LIMIT + 1))
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text length of 121 characters exceeds the limit of 120 characters"
        );
    }

    #[test]
    fn text_of_true_or_false_question_is_empty() {
        let result_with_error = TrueOrFalseQuestion::new().set_question("").cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text must not be empty"
        );
    }

    #[test]
    fn text_of_true_or_false_question_has_invalid_chars() {
        let result_with_error = TrueOrFalseQuestion::new()
            .set_question("Is the sky blue>")
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Question text contains an invalid character: '>'"
        );
    }

    #[test]
    fn time_limit_for_true_or_fail_question_exceeds_upper_bound_limit() {
        let result_with_error = TrueOrFalseQuestion::new()
            .set_time_to_answer(MAX_TIME_TO_ANSWER + 1)
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Time to answer must be between 5 and 240 seconds, while 241 was provided"
        );
    }

    #[test]
    fn time_limit_for_true_or_fail_question_subceeds_lower_bound_limit() {
        let result_with_error = TrueOrFalseQuestion::new()
            .set_time_to_answer(MIN_TIME_TO_ANSWER - 1)
            .cloned();
        assert!(result_with_error.is_err());
        assert_eq!(
            result_with_error.err().unwrap(),
            "Time to answer must be between 5 and 240 seconds, while 4 was provided"
        );
    }

    // SERIALIZATION TESTS
    #[test]
    fn serialize_quiz_question() {
        let quiz_question = QuizQuestion::new()
            .set_question("What is the capital of France?")
            .unwrap()
            .set_time_to_answer(10)
            .unwrap()
            .add_answer("A", false)
            .unwrap()
            .add_answer("B", true)
            .unwrap()
            .add_answer("C", false)
            .unwrap()
            .add_answer("D", false)
            .unwrap()
            .clone();

        let serialized = serde_json::to_string(&quiz_question).unwrap();
        let expected = r#"{"question":"What is the capital of France?","answers":[["A",false],["B",true],["C",false],["D",false]],"time_to_answer":10,"multi_select_mode":false}"#;
        assert_eq!(serialized, expected);
    }

    #[test]
    fn serialize_true_or_false_question() {
        let true_or_false_question = TrueOrFalseQuestion::new()
            .set_question("Is the sky blue?")
            .unwrap()
            .set_correct_answer(true)
            .set_time_to_answer(10)
            .unwrap()
            .clone();

        let serialized = serde_json::to_string(&true_or_false_question).unwrap();
        let expected =
            r#"{"question":"Is the sky blue?","correct_answer":true,"time_to_answer":10}"#;
        assert_eq!(serialized, expected);
    }

    #[test]
    fn serialize_question_list() {
        let question_list = super::QuestionList::new()
            .set_title("MY FIRST QUIZ")
            .unwrap()
            .add_question(super::QuestionType::Quiz(
                QuizQuestion::new()
                    .set_question("What is the capital of France?")
                    .unwrap()
                    .set_time_to_answer(10)
                    .unwrap()
                    .add_answer("A", false)
                    .unwrap()
                    .add_answer("B", true)
                    .unwrap()
                    .add_answer("C", false)
                    .unwrap()
                    .add_answer("D", false)
                    .unwrap()
                    .clone(),
            ))
            .add_question(super::QuestionType::Quiz(
                QuizQuestion::new()
                    .set_question("What is NOT the capital of Italy?")
                    .unwrap()
                    .set_multi_select_mode(true)
                    .set_time_to_answer(10)
                    .unwrap()
                    .add_answer("A", true)
                    .unwrap()
                    .add_answer("B", true)
                    .unwrap()
                    .add_answer("C", false)
                    .unwrap()
                    .add_answer("D", true)
                    .unwrap()
                    .clone(),
            ))
            .add_question(super::QuestionType::TrueFalse(
                TrueOrFalseQuestion::new()
                    .set_question("Is the sky blue?")
                    .unwrap()
                    .set_correct_answer(true)
                    .set_time_to_answer(10)
                    .unwrap()
                    .clone(),
            ))
            .clone();

        let serialized = serde_json::to_string(&question_list).unwrap();
        let expected = r#"{"title":"MY FIRST QUIZ","questions":[{"question":"What is the capital of France?","answers":[["A",false],["B",true],["C",false],["D",false]],"time_to_answer":10,"multi_select_mode":false},{"question":"What is NOT the capital of Italy?","answers":[["A",true],["B",true],["C",false],["D",true]],"time_to_answer":10,"multi_select_mode":true},{"question":"Is the sky blue?","correct_answer":true,"time_to_answer":10}]}"#;
        assert_eq!(serialized, expected);
    }

    #[test]
    fn serialize_quiz_question_has_only_one_answer() {
        let question_list = QuizQuestion::new()
            .set_question("What is the capital of France?")
            .unwrap()
            .set_time_to_answer(10)
            .unwrap()
            .add_answer("A", true)
            .unwrap()
            .clone();

        let failed_serialization = serde_json::to_string(&question_list);
        assert!(failed_serialization.is_err());
        assert_eq!(
            failed_serialization.err().unwrap().to_string(),
            "Number of answers must be four for a quiz question"
        );
    }

    #[test]
    fn serialize_quiz_question_has_no_right_answers() {
        let question_list = QuizQuestion::new()
            .set_question("What is the capital of France?")
            .unwrap()
            .set_time_to_answer(10)
            .unwrap()
            .add_answer("A", false)
            .unwrap()
            .add_answer("B", false)
            .unwrap()
            .add_answer("C", false)
            .unwrap()
            .add_answer("D", false)
            .unwrap()
            .clone();

        let failed_serialization = serde_json::to_string(&question_list);
        assert!(failed_serialization.is_err());
        assert_eq!(
            failed_serialization.err().unwrap().to_string(),
            "At least one correct answer must be provided"
        );
    }

    #[test]
    fn seralize_question_list_with_no_questions() {
        let question_list = super::QuestionList::new()
            .set_title("MY FIRST QUIZ")
            .unwrap()
            .clone();
        let failed_serialization = serde_json::to_string(&question_list);
        assert!(failed_serialization.is_err());
        assert_eq!(
            failed_serialization.err().unwrap().to_string(),
            "At least one question must be provided"
        );
    }

    // DESERIALIZATION TESTS
    #[test]
    fn deserialize_quiz_question() {
        // read the content of the file valid_quiz_question.json
        let serialized = include_str!("tests/data/valid_quiz_question.json");
        let deserialized: QuizQuestion = serde_json::from_str(serialized).unwrap();
        assert_eq!(
            deserialized,
            QuizQuestion {
                question: "What is the capital of France?".to_string(),
                answers: vec![
                    ("Paris".to_string(), true),
                    ("London".to_string(), false),
                    ("Berlin".to_string(), false),
                    ("Madrid".to_string(), false),
                ],
                time_to_answer: 10,
                multi_select_mode: false,
            }
        )
    }
    #[test]
    fn deserialize_true_or_false_question() {
        let serialized = include_str!("tests/data/valid_true_or_false_question.json");
        let deserialized: TrueOrFalseQuestion = serde_json::from_str(serialized).unwrap();
        assert_eq!(
            deserialized,
            TrueOrFalseQuestion {
                question: "Is this a valid question?".to_string(),
                correct_answer: true,
                time_to_answer: 10,
            }
        )
    }

    #[test]
    fn deserialize_question_list() {
        let serialized = include_str!("tests/data/valid_question_list.json");
        let deserialized: super::QuestionList = serde_json::from_str(serialized).unwrap();
        assert_eq!(
            deserialized,
            super::QuestionList {
                title: "MY FIRST QUIZ".to_string(),
                questions: vec![
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "What is the capital of France?".to_string(),
                        answers: vec![
                            ("Paris".to_string(), true),
                            ("London".to_string(), false),
                            ("Berlin".to_string(), false),
                            ("Madrid".to_string(), false),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: false,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "What is NOT the capital of Italy?".to_string(),
                        answers: vec![
                            ("Moscow".to_string(), true),
                            ("London".to_string(), true),
                            ("Rome".to_string(), false),
                            ("Prague".to_string(), true),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: true,
                    }),
                    super::QuestionType::TrueFalse(TrueOrFalseQuestion {
                        question: "Is the sky blue?".to_string(),
                        correct_answer: true,
                        time_to_answer: 10,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "When was the first Linux distribution created?".to_string(),
                        answers: vec![
                            ("1991".to_string(), true),
                            ("1992".to_string(), false),
                            ("1993".to_string(), false),
                            ("1994".to_string(), false),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: false,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "What is the capital of Germany?".to_string(),
                        answers: vec![
                            ("Moscow".to_string(), false),
                            ("London".to_string(), false),
                            ("Prague".to_string(), false),
                            ("Berlin".to_string(), true),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: false,
                    }),
                    super::QuestionType::TrueFalse(TrueOrFalseQuestion {
                        question: "Is it true that the Earth is flat?".to_string(),
                        correct_answer: false,
                        time_to_answer: 40,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "Which programming language is the best?".to_string(),
                        answers: vec![
                            ("Python".to_string(), true),
                            ("Java".to_string(), false),
                            ("C++".to_string(), false),
                            ("Rust".to_string(), true),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: false,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "How many muscles are in the quadriceps?".to_string(),
                        answers: vec![
                            ("1".to_string(), false),
                            ("2".to_string(), false),
                            ("3".to_string(), false),
                            ("4".to_string(), true),
                        ],
                        time_to_answer: 10,
                        multi_select_mode: false,
                    }),
                    super::QuestionType::Quiz(QuizQuestion {
                        question: "What is the difference between a chemical reaction and a nuclear reaction?"
                            .to_string(),
                        answers: vec![
                            (
                                "Chemical reactions rearrange atoms.".to_string(),
                                true
                            ),
                            (
                                "Chemical reactions change the nucleus.".to_string(),
                                false
                            ),
                            (
                                "Chemical reactions involve bond breaking.".to_string(),
                                false
                            ),
                            (
                                "Chemical reactions convert elements.".to_string(),
                                false
                            ),
                        ],
                        time_to_answer: 100,
                        multi_select_mode: false,
                    }),
                ],
            }
        );
    }

    #[test]
    fn deserialize_question_list_exceeding_title_length_limit() {
        let serialized = include_str!("tests/data/question_list_exceeding_length_of_title.json");
        let deserialized: Result<super::QuestionList, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Title text length of 121 characters exceeds the limit of 120 characters",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_question_list_title_is_empty() {
        let serialized = include_str!("tests/data/question_list_title_is_empty.json");
        let deserialized: Result<super::QuestionList, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message("Title text must not be empty", deserialized.err().unwrap());
    }
    #[test]
    fn deserialize_question_list_with_no_questions() {
        let serialized = include_str!("tests/data/question_list_with_no_questions.json");
        let deserialized: Result<super::QuestionList, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "At least one question must be provided",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_invalid_question_list() {
        let serialized = include_str!("tests/data/invalid.json");
        let deserialized: Result<super::QuestionList, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
    }

    #[test]
    fn deserialize_invalid_true_or_false_question() {
        let serialized = include_str!("tests/data/invalid.json");
        let deserialized: Result<super::TrueOrFalseQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
    }

    #[test]
    fn deserialize_invalid_quiz_quetion() {
        let serialized = include_str!("tests/data/invalid.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
    }

    #[test]
    fn deserialize_quiz_question_exceeding_question_length_limit() {
        let serialized = include_str!("tests/data/quiz_question_exceeding_length_of_question.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Question text length of 180 characters exceeds the limit of 120 characters",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_text_is_empty() {
        let serialized = include_str!("tests/data/quiz_question_text_is_empty.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Question text must not be empty",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_exceeding_time_to_answer_upper_limit() {
        let serialized = include_str!("tests/data/quiz_question_exceeding_time_to_answer.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Time to answer must be between 5 and 240 seconds, while 241 was provided",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_subceeding_time_to_answer_lower_limit() {
        let serialized = include_str!("tests/data/quiz_question_subceeding_time_to_answer.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Time to answer must be between 5 and 240 seconds, while 1 was provided",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_with_no_right_answers() {
        let serialized = include_str!("tests/data/quiz_question_with_no_right_answers.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "At least one correct answer must be provided",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_subceeding_answer_count() {
        let serialized = include_str!("tests/data/quiz_question_subceeding_answer_count.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Number of answers must be four for a quiz question",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_exceeding_answer_count() {
        let serialized = include_str!("tests/data/quiz_question_exceeding_answer_count.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Number of answers must be four for a quiz question",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_exceeding_answer_length_limit() {
        let serialized = include_str!("tests/data/quiz_question_exceeding_length_of_answer.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Answer text length of 76 characters exceeds the limit of 75 characters",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_quiz_question_answer_text_is_empty() {
        let serialized = include_str!("tests/data/quiz_question_answer_text_is_empty.json");
        let deserialized: Result<super::QuizQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message("Answer text must not be empty", deserialized.err().unwrap());
    }

    #[test]
    fn deserialize_true_or_false_question_exceeding_question_length_limit() {
        let serialized =
            include_str!("tests/data/true_or_false_question_exceeding_length_of_question.json");
        let deserialized: Result<super::TrueOrFalseQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Question text length of 893 characters exceeds the limit of 120 characters",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_true_or_false_question_text_is_empty() {
        let serialized = include_str!("tests/data/true_or_false_question_text_is_empty.json");
        let deserialized: Result<super::TrueOrFalseQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Question text must not be empty",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_true_or_false_quetion_exceeding_time_to_answer_upper_limit() {
        let serialized =
            include_str!("tests/data/true_or_false_question_exceeding_time_to_answer.json");
        let deserialized: Result<super::TrueOrFalseQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Time to answer must be between 5 and 240 seconds, while 241 was provided",
            deserialized.err().unwrap(),
        );
    }

    #[test]
    fn deserialize_true_or_false_question_subceeding_time_to_answer_lower_limit() {
        let serialized =
            include_str!("tests/data/true_or_false_question_subceeding_time_to_answer.json");
        let deserialized: Result<super::TrueOrFalseQuestion, _> = serde_json::from_str(serialized);
        assert!(deserialized.is_err());
        assert_contains_error_message(
            "Time to answer must be between 5 and 240 seconds, while 1 was provided",
            deserialized.err().unwrap(),
        );
    }

    fn assert_contains_error_message<T: Display>(expected_substring: &str, actual_error: T) {
        let actual_error_str = actual_error.to_string();
        assert!(
            actual_error_str.contains(expected_substring),
            "Expected error message to contain '{}', but found '{}'",
            expected_substring,
            actual_error_str
        );
    }
}

use std::{
    iter::{self, repeat_n},
    rc::Rc,
    str::FromStr,
};

use color_eyre::{
    eyre::{self, eyre},
    Result,
};
use crossterm::event::KeyCode;
use ratatui::{layout::Flex, prelude::*, widgets::Paragraph};
use serde::{Deserialize, Serialize};
use strum::FromRepr;

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::TINY_FONT_HEIGHT,
        button::{Button, ButtonStyleKind},
        form::{FocusableComponent, Focusables, Form},
        input::{Input, Validation},
        key_legend::KeyLegend,
        modal::Modal,
        multiline_tiny_ascii_text::MultiLineTinyAsciiText,
        numeric_input::NumericInput,
        select_input::SelectInput,
        Component,
    },
    structs::{
        mode_data::QuestionConfigureStruct,
        question_list::{
            QuestionList, QuestionType, QuizQuestion, TrueOrFalseQuestion, ANSWER_LENGTH_LIMIT,
            DEFAULT_TIME_TO_ANSWER, MAX_TIME_TO_ANSWER, MIN_TIME_TO_ANSWER, QUESTION_LENGTH_LIMIT,
            TITLE_AND_USERNAME_AND_QUESTION_PATTERN,
        },
    },
    styles::{LIGHT_GREEN, RED, WHITE},
    utils::string_utils::StringUtils,
};

use super::question_set_overview::QuestionSetOverviewData;

const QUIZ_QUESTION_INPUT_FIELD_COUNT: usize = 12;
const TRUE_FALSE_QUESTION_INPUT_FIELD_COUNT: usize = 4;

pub struct QuestionConfigure {
    form: Form,
    #[allow(unused)]
    data: QuestionConfigureStruct,
    show_question_delete_confirmation: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Copy, Serialize, Deserialize, Default)]
pub enum QuestionKindPure {
    #[default]
    Quiz,
    TrueFalse,
}

#[derive(Copy, Clone, FromRepr)]
#[repr(u8)]
enum FormAction {
    Finish = 0,
    PreviousQuestion = 1,
    NextQuestion = 2,
    AddQuestion = 3,
    DeleteQuestion = 4,
}

impl FromStr for QuestionKindPure {
    type Err = eyre::Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "quiz" => Ok(QuestionKindPure::Quiz),
            "true/false" => Ok(QuestionKindPure::TrueFalse),
            s => Err(eyre!("'{s}' cannot be converted any enum value of QuestionKindPure type! Possible options are 'quiz' and 'true/false'."))
        }
    }
}

impl QuestionConfigure {
    fn create_question_header(
        curr_question_index: usize,
        struct_data_clone_rc: Rc<QuestionConfigureStruct>,
        title: Option<String>,
        time_to_answer: Option<u16>,
        multi_select_mode: Option<bool>, // ignored when question_type := QuestionKindPure::TrueFalse
        question_type: QuestionKindPure,
    ) -> Focusables {
        vec![Box::new(SelectInput::new(
            "Question type".to_string(),
            match question_type {
                QuestionKindPure::TrueFalse => {
                    vec!["true/false".to_string(), "quiz".to_string()]
                }
                _ => vec!["quiz".to_string(), "true/false".to_string()],
            },
            Some(Box::new(move |new_value| {
                let new_question_list = if struct_data_clone_rc
                    .question_list
                    .questions
                    .get(curr_question_index)
                    .is_some()
                {
                    let mut data = struct_data_clone_rc.clone().question_list.clone();
                    data.questions.remove(curr_question_index);
                    data
                } else {
                    struct_data_clone_rc.clone().question_list.clone()
                };

                match QuestionKindPure::from_str(new_value)? {
                    QuestionKindPure::Quiz => Ok(Some(Action::ChangeMode(
                        Mode::QuestionConfigure,
                        ModeData::QuestionConfigureData(QuestionConfigureStruct {
                            default_question_type: QuestionKindPure::Quiz,
                            question_list: new_question_list,
                            curr_question_index,
                        }),
                    ))),
                    QuestionKindPure::TrueFalse => Ok(Some(Action::ChangeMode(
                        Mode::QuestionConfigure,
                        ModeData::QuestionConfigureData(QuestionConfigureStruct {
                            default_question_type: QuestionKindPure::TrueFalse,
                            question_list: new_question_list,
                            curr_question_index,
                        }),
                    ))),
                }
            })),
        )) as Box<dyn FocusableComponent>]
        .into_iter()
        .chain(
            matches!(question_type, QuestionKindPure::Quiz)
                .then(|| {
                    let multi_select_mode = multi_select_mode.unwrap_or(false);
                    vec![Box::new(SelectInput::new(
                        "multi-select mode".to_string(),
                        vec![
                            multi_select_mode.to_string(),
                            (!multi_select_mode).to_string(),
                        ],
                        None,
                    )) as Box<dyn FocusableComponent>]
                })
                .into_iter()
                .flatten(),
        )
        .chain(vec![
            Box::new(Input::with_validation(
                format!("Question [{}]", curr_question_index + 1),
                title,
                Validation::Active(Box::new(|value| {
                    if value.char_count() > QUESTION_LENGTH_LIMIT {
                        return Err(format!(
                            "MAX text length is {} ({})",
                            QUESTION_LENGTH_LIMIT,
                            value.char_count()
                        ));
                    }
                    value
                        .does_not_match(TITLE_AND_USERNAME_AND_QUESTION_PATTERN)
                        .map_or(Ok(value), |c| Err(format!("Invalid character: {}", c)))
                })),
            )) as Box<dyn FocusableComponent>,
            Box::new(NumericInput::with_validation(
                "⏳ Time to answer (seconds)".to_string(),
                time_to_answer
                    .map(|val| val as usize)
                    .or(Some(DEFAULT_TIME_TO_ANSWER as usize)),
                Validation::Active(Box::new(|value| {
                    let error_msg =
                        format!("TTA range [{}, {}]", MIN_TIME_TO_ANSWER, MAX_TIME_TO_ANSWER);
                    let numeric_value = value.parse::<u8>().map_err(|_| error_msg.clone())?;
                    if !(MIN_TIME_TO_ANSWER..=MAX_TIME_TO_ANSWER).contains(&numeric_value) {
                        return Err(error_msg);
                    }
                    Ok(value)
                })),
            )) as Box<dyn FocusableComponent>,
        ])
        .collect()
    }

    fn is_curr_question_new(curr_question_index: usize, existing_questions_len: usize) -> bool {
        curr_question_index >= existing_questions_len
    }

    fn create_question_footer(
        curr_question_index: usize,
        existing_questions_len: usize,
    ) -> Focusables {
        let mut output: Focusables = Vec::with_capacity(5);
        output.push(Box::new(Button::new(
            "🏁 Finish (overview)".to_string(),
            Box::new(|_| Ok(Some(Action::FormSubmitWithId(FormAction::Finish as u8)))),
            ButtonStyleKind::Outlined,
            WHITE,
            None,
        )));
        if curr_question_index != 0 {
            output.push(Box::new(Button::new(
                "◄ Previous question".to_string(),
                Box::new(move |_| {
                    Ok(Some(Action::FormSubmitWithId(
                        FormAction::PreviousQuestion as u8,
                    )))
                }),
                ButtonStyleKind::Filled,
                WHITE,
                None,
            )))
        }

        output.push(Box::new(Button::new(
            "＋  Add another question".to_string(),
            Box::new(move |_| {
                Ok(Some(Action::FormSubmitWithId(
                    FormAction::AddQuestion as u8,
                )))
            }),
            ButtonStyleKind::Filled,
            LIGHT_GREEN,
            None,
        )));

        if curr_question_index + 1 < existing_questions_len {
            output.push(Box::new(Button::new(
                "Next question ►".to_string(),
                Box::new(move |_| {
                    Ok(Some(Action::FormSubmitWithId(
                        FormAction::NextQuestion as u8,
                    )))
                }),
                ButtonStyleKind::Filled,
                WHITE,
                None,
            )));
        }

        if existing_questions_len != 0 {
            output.push(Box::new(Button::new(
                "❌  Delete this question".to_string(),
                Box::new(|_| {
                    Ok(Some(Action::FormSubmitWithId(
                        FormAction::DeleteQuestion as u8,
                    )))
                }),
                ButtonStyleKind::Outlined,
                WHITE,
                Some(RED),
            )));
        }

        output
    }

    fn create_quiz_question_inputs(existing_questions: Option<&QuizQuestion>) -> Focusables {
        let is_correct_options_vec: Vec<Vec<String>> = existing_questions
            .as_ref()
            .map(|QuizQuestion { answers, .. }| {
                answers
                    .iter()
                    .map(|(_, is_correct)| vec![is_correct.to_string(), (!is_correct).to_string()])
                    .collect()
            })
            .unwrap_or(repeat_n(vec!["false".to_string(), "true".to_string()], 4).collect());
        let answers_vec: Vec<Option<String>> = existing_questions
            .map(|QuizQuestion { answers, .. }| {
                answers
                    .iter()
                    .map(|(answer, _)| Some(answer.clone()))
                    .collect()
            })
            .unwrap_or(repeat_n(None, 4).collect());
        ['A', 'B', 'C', 'D']
            .iter()
            .zip(is_correct_options_vec)
            .zip(answers_vec)
            .flat_map(|((question_char, is_correct_options), answer)| {
                let answer_input_tuple: Focusables = vec![
                    Box::new(Input::with_validation(
                        format!("Answer {question_char}"),
                        answer,
                        Validation::Active(Box::new(|value| {
                            if value.char_count() > ANSWER_LENGTH_LIMIT {
                                return Err(format!(
                                    "MAX text length is {} ({})",
                                    ANSWER_LENGTH_LIMIT,
                                    value.char_count()
                                ));
                            }
                            Ok(value)
                        })),
                    )),
                    Box::new(SelectInput::new(
                        "Correct answer".to_string(),
                        is_correct_options,
                        None,
                    )),
                ];
                answer_input_tuple
            })
            .collect()
    }

    fn create_true_false_question_input(existing_value: Option<bool>) -> Focusables {
        let default_option = existing_value.unwrap_or_default();
        vec![Box::new(SelectInput::new(
            "Correct answer".to_string(),
            vec![default_option.to_string(), (!default_option).to_string()],
            None,
        ))]
    }

    fn create_form(
        curr_question_index: usize,
        existing_questions_len: usize,
        struct_data_clone_rc: Rc<QuestionConfigureStruct>,
        existing_question: Option<&QuestionType>,
        default_question_type: QuestionKindPure,
    ) -> Form {
        let footer = Self::create_question_footer(curr_question_index, existing_questions_len);
        let (header, form_inputs) = match existing_question {
            Some(QuestionType::Quiz(quiz_question)) => (
                Self::create_question_header(
                    curr_question_index,
                    struct_data_clone_rc,
                    Some(quiz_question.question.clone()),
                    Some(quiz_question.time_to_answer as u16),
                    Some(quiz_question.multi_select_mode),
                    QuestionKindPure::Quiz,
                ),
                Self::create_quiz_question_inputs(Some(quiz_question)),
            ),
            Some(QuestionType::TrueFalse(true_false_question)) => (
                Self::create_question_header(
                    curr_question_index,
                    struct_data_clone_rc,
                    Some(true_false_question.question.clone()),
                    Some(true_false_question.time_to_answer as u16),
                    None,
                    QuestionKindPure::TrueFalse,
                ),
                Self::create_true_false_question_input(Some(true_false_question.correct_answer)),
            ),
            _ => (
                Self::create_question_header(
                    curr_question_index,
                    struct_data_clone_rc,
                    None,
                    None,
                    None,
                    default_question_type,
                ),
                if matches!(default_question_type, QuestionKindPure::Quiz) {
                    Self::create_quiz_question_inputs(None)
                } else {
                    Self::create_true_false_question_input(None)
                },
            ),
        };
        let form_data: Focusables = header
            .into_iter()
            .chain(form_inputs)
            .chain(footer)
            .collect();
        Form::new(
            form_data,
            Some(Box::new(|key, focusables_len, focus_index| {
                // fixme: multi-select choice input field handling
                let is_quiz_question = focusables_len >= 10;

                match is_quiz_question {
                    true => match (focus_index, key) {
                        (1, KeyCode::Down) => Some(2),
                        (i @ (0..=11), KeyCode::Down) => Some(i + 2),
                        (12.., KeyCode::Down) => Some(0),

                        (0 | 1, KeyCode::Up) => Some(focusables_len - 1),
                        (i @ (2..=11), KeyCode::Up) => Some(i - 2),
                        (12.., KeyCode::Up) => Some(10),

                        (i, KeyCode::Right) => Some((i + 1) % focusables_len),
                        (i, KeyCode::Left) => Some(i.checked_sub(1).unwrap_or(focusables_len - 1)),
                        _ => None,
                    },
                    false => match (focus_index, key) {
                        (i @ (0 | 2 | 3), KeyCode::Down) => Some(i + 1),
                        (1, KeyCode::Down) => Some(3),
                        (4.., KeyCode::Down) => Some(0),

                        (0, KeyCode::Up) => Some(focusables_len - 1),
                        (1, KeyCode::Up) => Some(0),
                        (i @ (2 | 3), KeyCode::Up) => Some(i - 2),
                        (4.., KeyCode::Up) => Some(3),

                        (i, KeyCode::Right) => Some((i + 1) % focusables_len),
                        (i, KeyCode::Left) => Some(i.checked_sub(1).unwrap_or(focusables_len - 1)),
                        _ => None,
                    },
                }
            })),
            true,
        )
    }

    pub fn new(data: QuestionConfigureStruct) -> Self {
        let existing_questions_len = &data.question_list.questions.len();
        let data_rced = Rc::from(data.clone());
        let form = Self::create_form(
            data_rced.curr_question_index,
            *existing_questions_len,
            data_rced.clone(),
            data_rced
                .question_list
                .questions
                .get(data_rced.curr_question_index),
            data_rced.default_question_type,
        );
        Self {
            form,
            data,
            show_question_delete_confirmation: false,
        }
    }
}

impl Component for QuestionConfigure {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        match (self.show_question_delete_confirmation, key) {
            (true, key) => match key.code {
                KeyCode::Char('Y') | KeyCode::Char('y') => {
                    let mut questions = self.data.question_list.clone().questions;

                    if !Self::is_curr_question_new(
                        self.data.curr_question_index,
                        self.data.question_list.questions.len(),
                    ) {
                        questions.remove(self.data.curr_question_index);
                    }

                    Ok(Some(Action::ChangeMode(
                        Mode::QuestionConfigure,
                        ModeData::QuestionConfigureData(QuestionConfigureStruct {
                            curr_question_index: self.data.curr_question_index.saturating_sub(1),
                            question_list: QuestionList {
                                title: self.data.question_list.title.clone(),
                                questions,
                            },
                            ..Default::default()
                        }),
                    )))
                }
                KeyCode::Char('N') | KeyCode::Char('n') => {
                    self.show_question_delete_confirmation = false;
                    Ok(Some(Action::Handled))
                }
                _ => Ok(Some(Action::Handled)),
            },
            (false, key) => self.form.handle_key_event(key),
        }
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        let form_action = match action {
            Action::FormSubmitWithId(id) => match FormAction::from_repr(id) {
                Some(form_action) => form_action,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };

        if matches!(form_action, FormAction::DeleteQuestion) {
            self.show_question_delete_confirmation = true;
            return Ok(Some(Action::Handled));
        }

        let new_question = match self.form.get_values_as_vec().as_slice() {
            [question_type, rest @ ..] => {
                let question_type = QuestionKindPure::from_str(question_type.as_str())?;
                let (question, multi_select_mode, time_to_answer, rest): (
                    String,
                    Option<bool>,
                    String,
                    Vec<String>,
                ) = match question_type {
                    QuestionKindPure::Quiz => (
                        rest[1].clone(),
                        Some(rest[0].parse::<bool>()?),
                        rest[2].clone(),
                        rest[3..].to_vec(),
                    ),
                    QuestionKindPure::TrueFalse => {
                        (rest[0].clone(), None, rest[1].clone(), rest[2..].to_vec())
                    }
                };
                if question.is_empty() {
                    return Ok(Some(Action::Alert(
                        "Question must be filled in!".to_string(),
                        AlertKind::Warning,
                    )));
                }
                match question_type {
                    QuestionKindPure::Quiz => match &rest[..] {
                        [answer_a, is_correct_a, answer_b, is_correct_b, answer_c, is_correct_c, answer_d, is_correct_d, ..] =>
                        {
                            let new_question = QuestionType::Quiz(QuizQuestion {
                                question: question.clone(),
                                time_to_answer: time_to_answer.parse()?,
                                answers: vec![
                                    (answer_a.clone(), is_correct_a.parse()?),
                                    (answer_b.clone(), is_correct_b.parse()?),
                                    (answer_c.clone(), is_correct_c.parse()?),
                                    (answer_d.clone(), is_correct_d.parse()?),
                                ],
                                multi_select_mode: multi_select_mode.unwrap_or(false),
                            });
                            if new_question
                                .as_quiz_question()
                                .is_none_or(|question| question.question.is_blank())
                            {
                                return Ok(Some(Action::Alert(
                                    "Question must be filled in!".to_string(),
                                    AlertKind::Warning,
                                )));
                            }
                            if new_question.as_quiz_question().is_none_or(|question| {
                                question.answers.iter().all(|(_, is_correct)| !*is_correct)
                            }) {
                                return Ok(Some(Action::Alert(
                                    "There must be at least one correct answer!".to_string(),
                                    AlertKind::Warning,
                                )));
                            }
                            if new_question.as_quiz_question().is_none_or(|question| {
                                question.answers.iter().all(|(answer, _)| answer.is_blank())
                            }) {
                                return Ok(Some(Action::Alert(
                                    "All answers must be filled in!".to_string(),
                                    AlertKind::Warning,
                                )));
                            }
                            Some(new_question)
                        }
                        _ => None,
                    },
                    QuestionKindPure::TrueFalse => match &rest[..] {
                        [correct_answer, ..] => {
                            Some(QuestionType::TrueFalse(TrueOrFalseQuestion {
                                question: question.clone(),
                                time_to_answer: time_to_answer.parse()?,
                                correct_answer: correct_answer.parse()?,
                            }))
                        }
                        _ => None,
                    },
                }
            }
            _ => None,
        };

        match (
            self.data
                .question_list
                .questions
                .get(self.data.curr_question_index),
            new_question,
        ) {
            (Some(_), Some(new_question_some)) => {
                self.data.question_list.questions[self.data.curr_question_index] = new_question_some
            }
            (None, Some(new_question_some)) => {
                self.data.question_list.questions.push(new_question_some)
            }
            _ => return Ok(None),
        }
        match form_action {
            FormAction::Finish => Ok(Some(Action::ChangeMode(
                Mode::QuestionSetOverview,
                ModeData::QuestionSetOverview(QuestionSetOverviewData {
                    question_list: self.data.question_list.clone(),
                    file_path: None,
                }),
            ))),
            FormAction::PreviousQuestion => Ok(Some(Action::ChangeMode(
                Mode::QuestionConfigure,
                ModeData::QuestionConfigureData(QuestionConfigureStruct {
                    curr_question_index: self.data.curr_question_index - 1,
                    ..self.data.clone()
                }),
            ))),
            FormAction::NextQuestion => Ok(Some(Action::ChangeMode(
                Mode::QuestionConfigure,
                ModeData::QuestionConfigureData(QuestionConfigureStruct {
                    curr_question_index: self.data.curr_question_index + 1,
                    ..self.data.clone()
                }),
            ))),
            FormAction::AddQuestion => Ok(Some(Action::ChangeMode(
                Mode::QuestionConfigure,
                ModeData::QuestionConfigureData(QuestionConfigureStruct {
                    curr_question_index: self.data.question_list.questions.len(),
                    ..self.data.clone()
                }),
            ))),
            _ => Ok(Some(Action::Handled)),
        }
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let is_quiz_question = matches!(
            (
                self.data.default_question_type,
                self.data
                    .question_list
                    .questions
                    .get(self.data.curr_question_index)
            ),
            (QuestionKindPure::Quiz, None) | (_, Some(QuestionType::Quiz(_)))
        );

        let [horizontal_layout_limit] = Layout::horizontal(vec![Constraint::Percentage(85)])
            .flex(Flex::Center)
            .areas(area);

        let [title_layout, question_type_select_layout, question_header_layout, ref question_layout @ .., footer_question_layout, footer_msg_layout] =
            Layout::vertical(
                [
                    Constraint::Length(TINY_FONT_HEIGHT as u16 * 2 + 1),
                    Constraint::Length(3),
                ]
                .into_iter()
                .chain(iter::repeat_n(Constraint::Length(3), 6))
                .chain([Constraint::Length(1)]),
            )
            .flex(Flex::SpaceAround)
            .areas::<9>(horizontal_layout_limit);

        let (question_type_select_layout, multi_select_layout) =
            create_question_type_select_layout(question_type_select_layout, is_quiz_question);
        let question_header_layout = create_question_header_layout(question_header_layout);
        let question_layout_vec = create_question_layout_vec(question_layout, is_quiz_question);
        let footer_question_layout = create_footer_question_layout(
            footer_question_layout,
            self.form.focusables_len(),
            is_quiz_question,
        );

        let complete_form_layout: Vec<Rect> = [question_type_select_layout]
            .into_iter()
            .chain(if let Some(multi_select_layout) = multi_select_layout {
                vec![multi_select_layout]
            } else {
                vec![]
            })
            .chain(question_header_layout)
            .chain(question_layout_vec)
            .chain(footer_question_layout)
            .collect();
        MultiLineTinyAsciiText::new(
            format!(
                "Configuring '{}' question set",
                self.data.question_list.title.trim_to_n_chars(50)
            ),
            2,
        )
        .draw(frame, title_layout);

        self.form.draw(frame, complete_form_layout)?;
        frame.render_widget(
            Paragraph::new("🗒️ Every action (except delete) will save the current question.")
                .dim()
                .centered(),
            footer_msg_layout,
        );

        if self.show_question_delete_confirmation {
            Modal::new(
                "Are you sure to delete this question? 🤔".to_string(),
                None,
                None,
                KeyLegend::default(),
            )
            .draw(frame, area);
        }

        Ok(())
    }
}

fn create_question_type_select_layout(
    layout: Rect,
    is_quiz_question: bool,
) -> (Rect, Option<Rect>) {
    if is_quiz_question {
        let quiz_type_and_multichoice =
            Layout::horizontal(vec![Constraint::Length(40), Constraint::Length(30)])
                .flex(Flex::Center)
                .split(layout);
        (
            quiz_type_and_multichoice[0],
            Some(quiz_type_and_multichoice[1]),
        )
    } else {
        (
            Layout::horizontal(vec![Constraint::Length(40)])
                .flex(Flex::Center)
                .split(layout)[0],
            None,
        )
    }
}

fn create_question_header_layout(layout: Rect) -> Vec<Rect> {
    Layout::horizontal(vec![Constraint::Fill(1), Constraint::Length(30)])
        .flex(Flex::Center)
        .areas::<2>(layout)
        .to_vec()
}

fn create_question_layout_vec(question_layout: &[Rect], is_quiz_question: bool) -> Vec<Rect> {
    let mut question_layout_vec: Vec<Rect> = question_layout
        .iter()
        .flat_map(|answer_layout| {
            Layout::horizontal(vec![Constraint::Fill(1), Constraint::Length(30)])
                .flex(Flex::Center)
                .areas::<2>(*answer_layout)
        })
        .collect();

    if !is_quiz_question {
        question_layout_vec = Layout::horizontal(vec![Constraint::Length(40)])
            .flex(Flex::Center)
            .split(question_layout[1])
            .to_vec();
    }

    question_layout_vec
}

fn create_footer_question_layout(
    layout: Rect,
    focusables_len: usize,
    is_quiz_question: bool,
) -> Vec<Rect> {
    Layout::horizontal(repeat_n(
        Constraint::Length(28),
        focusables_len
            - if is_quiz_question {
                QUIZ_QUESTION_INPUT_FIELD_COUNT
            } else {
                TRUE_FALSE_QUESTION_INPUT_FIELD_COUNT
            },
    ))
    .flex(Flex::Center)
    .spacing(5)
    .split(layout)
    .to_vec()
}

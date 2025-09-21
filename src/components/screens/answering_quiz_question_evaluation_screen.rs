use std::cmp::min;

use color_eyre::Result;
use rand::Rng;
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, Padding, Paragraph},
};
use serde::{Deserialize, Serialize};

use crate::{
    action::Action,
    components::{
        button::{Button, ButtonStyleKind},
        form::{Focusables, Form},
        Component,
    },
    styles::{
        BLACK, DARK_BLUE, DARK_GRAY, LIGHT_GREEN, LIGHT_RED, LIGHT_YELLOW, RED, VERY_LIGHT_GREEN,
        WHITE,
    },
    utils::{
        question_constants::{
            FAILURE_PHRASES, FAIL_CROSS, OK_CHECK, QUESTION_MAX_LINES, SUCCESS_PHRASES,
        },
        string_utils::{StringSliceWrapper, StringUtils},
    },
};

use super::common_answering_screen::render_question;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringQuizQuestionEvaluationScreenData {
    pub question: String,
    pub answers: Vec<(String, bool)>,
    pub answered_right: bool,
    pub is_host: bool,
}

pub struct AnsweringQuizQuestionEvaluationScreen {
    answer_buttons: Vec<Button>,
    phrase: &'static str,
    question: String,
    answered_right: bool,
    answers: Vec<String>,
    is_host: bool,
    form: Form,
}

impl AnsweringQuizQuestionEvaluationScreen {
    pub fn new(
        AnsweringQuizQuestionEvaluationScreenData {
            question,
            answers,
            answered_right,
            is_host,
        }: AnsweringQuizQuestionEvaluationScreenData,
    ) -> Self {
        let mut rng = rand::rng();
        let phrase = match answered_right {
            true => SUCCESS_PHRASES[rng.random_range(0..SUCCESS_PHRASES.len())],
            false => FAILURE_PHRASES[rng.random_range(0..FAILURE_PHRASES.len())],
        };
        let answers_raw: Vec<String> = answers.iter().map(|(answer, _)| answer.clone()).collect();
        let answer_buttons: Vec<Button> = answers
            .into_iter()
            .zip([RED, DARK_BLUE, LIGHT_YELLOW, LIGHT_GREEN])
            .map(|((answer, is_correct), color)| {
                Button::new(
                    String::from(if is_correct { "✓ " } else { "⛌  " }) + answer.as_str(),
                    Box::new(|_| Ok(None)),
                    ButtonStyleKind::Filled,
                    if is_correct { color } else { DARK_GRAY },
                    None,
                )
            })
            .collect();

        let form_active_elements: Focusables = if is_host {
            vec![Box::new(Button::new(
                "▶ Continue".to_string(),
                Box::new(|_| Ok(Some(Action::ShowLeaderBoard))),
                ButtonStyleKind::Filled,
                WHITE,
                None,
            ))]
        } else {
            vec![]
        };

        Self {
            answer_buttons,
            phrase,
            question,
            answered_right,
            answers: answers_raw,
            is_host,
            form: Form::new(form_active_elements, None, is_host),
        }
    }
}

impl Component for AnsweringQuizQuestionEvaluationScreen {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        match self.is_host {
            true => self.form.handle_key_event(key),
            false => Ok(None),
        }
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let answer_space_width = (0.9 * 0.25 * area.width as f32).ceil() as u16;
        let max_answer_height = min(
            self.answers
                .iter()
                .map(|answer| answer.calc_line_count(answer_space_width))
                .max()
                .unwrap_or(1),
            3,
        ) + 2;

        let [question_layout, phrase_layout, button_layout] = Layout::vertical(vec![
            Constraint::Length((QUESTION_MAX_LINES * 2) + QUESTION_MAX_LINES - 1),
            Constraint::Length(3),
            Constraint::Max(12),
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

        let [answered_right_symbol_left_layout, phrase_text_layout, answered_right_symbol_right_layout] =
            Layout::horizontal(vec![
                Constraint::Length(5),
                Constraint::Length(self.phrase.char_count() as u16 + 3), // + 3 because of some emojis take more space than the single column
                Constraint::Length(5),
            ])
            .flex(Flex::Center)
            .spacing(3)
            .areas(phrase_layout);

        let [button_layout] = Layout::horizontal(vec![Constraint::Percentage(90)])
            .flex(Flex::Center)
            .areas(button_layout);

        let [left_and_right_q_layout] =
            Layout::vertical(vec![Constraint::Length(max_answer_height)])
                .flex(Flex::Center)
                .areas(button_layout);
        let left_and_right_q_layout =
            Layout::horizontal(vec![Constraint::Percentage(25), Constraint::Percentage(25)])
                .flex(Flex::SpaceBetween)
                .areas::<2>(left_and_right_q_layout);

        let [top_and_bottom_q_layout] = Layout::horizontal(vec![Constraint::Percentage(25)])
            .flex(Flex::Center)
            .areas(button_layout);
        let [top_q_layout, bottom_q_layout] = Layout::vertical(vec![
            Constraint::Length(max_answer_height),
            Constraint::Length(max_answer_height),
        ])
        .flex(Flex::SpaceBetween)
        .areas(top_and_bottom_q_layout);

        let button_layout: Vec<Rect> = [top_q_layout]
            .into_iter()
            .chain(left_and_right_q_layout)
            .chain([bottom_q_layout])
            .collect();

        let [continue_button_layout] = Layout::vertical(vec![Constraint::Length(3)])
            .flex(Flex::End)
            .vertical_margin(1)
            .areas(area);
        let [continue_button_layout] = Layout::horizontal(vec![Constraint::Length(20)])
            .flex(Flex::End)
            .horizontal_margin(2)
            .areas(continue_button_layout);

        let phrase_paragraph = Paragraph::new(self.phrase)
            .centered()
            .fg(DARK_GRAY)
            .block(Block::new().padding(Padding::vertical(1)))
            .bold();

        render_question(frame, question_layout, &self.question)?;

        if !self.is_host {
            frame.render_widget(phrase_paragraph, phrase_text_layout);
            let symbol_paragraph = match self.answered_right {
                true => {
                    frame.render_widget(Block::new().bg(VERY_LIGHT_GREEN), phrase_layout);
                    Paragraph::new(OK_CHECK).fg(BLACK).bold()
                }
                false => {
                    frame.render_widget(Block::new().bg(LIGHT_RED), phrase_layout);
                    Paragraph::new(FAIL_CROSS).fg(BLACK).bold()
                }
            };
            frame.render_widget(
                symbol_paragraph.clone().right_aligned(),
                answered_right_symbol_left_layout,
            );
            frame.render_widget(
                symbol_paragraph.left_aligned(),
                answered_right_symbol_right_layout,
            );
        }

        for (button, btn_layout) in self.answer_buttons.iter_mut().zip(button_layout) {
            button.draw(frame, btn_layout);
        }

        if self.is_host {
            self.form.draw(frame, vec![continue_button_layout]);
        }

        Ok(())
    }
}

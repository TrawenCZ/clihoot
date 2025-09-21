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
    styles::{BLACK, DARK_GRAY, LIGHT_GREEN, LIGHT_RED, RED, VERY_LIGHT_GREEN, WHITE},
    utils::{
        question_constants::{
            FAILURE_PHRASES, FAIL_CROSS, OK_CHECK, QUESTION_MAX_LINES, SUCCESS_PHRASES,
        },
        string_utils::StringSliceWrapper,
    },
};

use super::common_answering_screen::render_question;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringTrueFalseQuestionEvaluationScreenData {
    pub question: String,
    pub correct_answer: bool,
    pub answered_right: bool,
    pub is_host: bool,
}
pub struct AnsweringTrueFalseQuestionEvaluationScreen {
    answer_buttons: Vec<Button>,
    phrase: &'static str,
    question: String,
    answered_right: bool,
    is_host: bool,
    form: Form,
}

impl AnsweringTrueFalseQuestionEvaluationScreen {
    pub fn new(
        AnsweringTrueFalseQuestionEvaluationScreenData {
            question,
            correct_answer,
            answered_right,
            is_host,
        }: AnsweringTrueFalseQuestionEvaluationScreenData,
    ) -> Self {
        let mut rng = rand::rng();
        let phrase = match answered_right {
            true => SUCCESS_PHRASES[rng.random_range(0..SUCCESS_PHRASES.len())],
            false => FAILURE_PHRASES[rng.random_range(0..FAILURE_PHRASES.len())],
        };
        let ([true_mark, false_mark], true_color, false_color) = if correct_answer {
            (["✓ ", "⛌  "], LIGHT_GREEN, DARK_GRAY)
        } else {
            (["⛌  ", "✓ "], DARK_GRAY, RED)
        };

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
            answer_buttons: vec![
                Button::new(
                    true_mark.to_string() + "True",
                    Box::new(|_| Ok(None)),
                    ButtonStyleKind::Filled,
                    true_color,
                    Some(BLACK),
                ),
                Button::new(
                    false_mark.to_string() + "False",
                    Box::new(|_| Ok(None)),
                    ButtonStyleKind::Filled,
                    false_color,
                    Some(BLACK),
                ),
            ],
            phrase,
            question,
            answered_right,
            is_host,
            form: Form::new(form_active_elements, None, is_host),
        }
    }
}

impl Component for AnsweringTrueFalseQuestionEvaluationScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        match self.is_host {
            true => self.form.handle_key_event(key),
            false => Ok(None),
        }
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [question_layout, phrase_layout, button_layout] = Layout::vertical(vec![
            Constraint::Length((QUESTION_MAX_LINES * 2) + QUESTION_MAX_LINES - 1),
            Constraint::Length(3),
            Constraint::Length(3),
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

        let button_layout =
            Layout::horizontal(vec![Constraint::Percentage(25), Constraint::Percentage(25)])
                .flex(Flex::SpaceAround)
                .split(button_layout)
                .to_vec();

        let phrase_paragraph = Paragraph::new(self.phrase)
            .centered()
            .fg(DARK_GRAY)
            .block(Block::new().bg(WHITE).padding(Padding::vertical(1)))
            .bold();

        let [continue_button_layout] = Layout::vertical(vec![Constraint::Length(3)])
            .flex(Flex::End)
            .vertical_margin(1)
            .areas(area);
        let [continue_button_layout] = Layout::horizontal(vec![Constraint::Length(20)])
            .flex(Flex::End)
            .horizontal_margin(2)
            .areas(continue_button_layout);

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

        if self.is_host {
            self.form.draw(frame, vec![continue_button_layout]);
        }

        for (button, btn_layout) in self.answer_buttons.iter_mut().zip(button_layout) {
            button.draw(frame, btn_layout)?;
        }

        Ok(())
    }
}

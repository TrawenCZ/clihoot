use std::time::Duration;

use color_eyre::Result;
use ratatui::{layout::Flex, prelude::*};

use super::{
    answering_quiz_question_screen::get_choose_answer_action,
    common_answering_screen::{render_question, timer_component},
};
use crate::structs::answer::Answer;
use crate::{
    action::Action,
    components::{
        button::{Button, ButtonStyleKind},
        form::Form,
        Component,
    },
    structs::partial_question_list::RedactedTrueOrFalseQuestion,
    styles::{LIGHT_GREEN, RED},
    utils::{question_constants::QUESTION_MAX_LINES, timer::Timer},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnsweringTrueFalseScreenData {
    pub question: RedactedTrueOrFalseQuestion,
    pub is_host: bool,
}

pub struct AnsweringTrueFalseScreen {
    form: Form,
    timer: Timer,
    question: String,
    is_host: bool,
}

impl AnsweringTrueFalseScreen {
    pub fn new(
        AnsweringTrueFalseScreenData { question, is_host }: AnsweringTrueFalseScreenData,
    ) -> Self {
        Self {
            form: Form::new(
                vec![
                    Box::new(Button::new(
                        "True".to_string(),
                        Box::new(|_| get_choose_answer_action(1)),
                        ButtonStyleKind::Filled,
                        LIGHT_GREEN,
                        None,
                    )),
                    Box::new(Button::new(
                        "False".to_string(),
                        Box::new(|_| get_choose_answer_action(0)),
                        ButtonStyleKind::Filled,
                        RED,
                        None,
                    )),
                ],
                None,
                !is_host,
            ),
            timer: Timer::new(Duration::new(question.time_to_answer.into(), 0)),
            question: question.question,
            is_host,
        }
    }
}

impl Component for AnsweringTrueFalseScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        if self.is_host {
            return Ok(None);
        }
        self.form.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        if let Action::ChooseAnswer { answer_index } = action {
            return Ok(Some(Action::SendAnswer {
                answer: Answer::TrueFalse(answer_index == 1),
                remaining_time: self.timer.remaining(),
            }));
        }
        Ok(None)
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.timer.tick(1000);

        let [question_layout, timer_layout, button_layout] = Layout::vertical(vec![
            Constraint::Length((QUESTION_MAX_LINES * 2) + QUESTION_MAX_LINES - 1),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

        let button_layout =
            Layout::horizontal(vec![Constraint::Percentage(25), Constraint::Percentage(25)])
                .flex(Flex::SpaceAround)
                .split(button_layout);

        let timer_paragraph = timer_component(&self.timer);
        render_question(frame, question_layout, &self.question)?;
        frame.render_widget(timer_paragraph, timer_layout);
        self.form.draw(frame, button_layout.to_vec());

        Ok(())
    }
}

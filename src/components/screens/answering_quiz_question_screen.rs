use std::{cmp::min, iter::repeat_n, time::Duration};

use color_eyre::Result;
use crossterm::event::KeyCode;
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, BorderType},
};

use crate::{
    action::Action,
    components::{
        button::{Button, ButtonStyleKind},
        form::{FocusableComponent, Focusables, Form},
        Component,
    },
    structs::partial_question_list::RedactedQuizQuestion,
    styles::{DARK_BLUE, LIGHT_GREEN, LIGHT_YELLOW, RED, WHITE},
    utils::{question_constants::QUESTION_MAX_LINES, string_utils::StringUtils, timer::Timer},
};
use crate::{action::AlertKind, structs::answer::Answer};

use super::common_answering_screen::{render_question, timer_component};

pub struct AnsweringQuizQuestionScreenData {
    pub question: RedactedQuizQuestion,
    pub is_host: bool,
}

pub struct AnsweringQuizQuestionScreen {
    form: Form,
    timer: Timer,
    question: String,
    chosen_answers_mask: Vec<bool>,
    answers: Vec<String>,
    is_host: bool,
}

pub fn get_choose_answer_action(answer_index: usize) -> Result<Option<Action>> {
    Ok(Some(Action::ChooseAnswer { answer_index }))
}

impl AnsweringQuizQuestionScreen {
    pub fn new(
        AnsweringQuizQuestionScreenData { question, is_host }: AnsweringQuizQuestionScreenData,
    ) -> Self {
        let answer_buttons: Focusables = question
            .answers
            .iter()
            .enumerate()
            .zip([RED, DARK_BLUE, LIGHT_YELLOW, LIGHT_GREEN])
            .map(|((answer_index, answer), color)| {
                Box::new(Button::new(
                    answer.clone(),
                    Box::new(move |_| match question.multi_select_mode {
                        true => Ok(Some(Action::ToggleAnswer { answer_index })),
                        false => Ok(Some(Action::ChooseAnswer { answer_index })),
                    }),
                    ButtonStyleKind::Filled,
                    color,
                    None,
                )) as Box<dyn FocusableComponent>
            })
            .chain(match question.multi_select_mode && !is_host {
                true => vec![Box::new(Button::new(
                    "▶  Confirm and send".to_string(),
                    Box::new(|_| Ok(Some(Action::FormSubmit))),
                    ButtonStyleKind::Outlined,
                    WHITE,
                    None,
                )) as Box<dyn FocusableComponent>],
                false => vec![],
            })
            .collect();
        Self {
            form: Form::new(
                answer_buttons,
                Some(Box::new(move |key, _, curr_index| {
                    let default_index_result = match key {
                        KeyCode::Up => Some(0),
                        KeyCode::Left => Some(1),
                        KeyCode::Right => Some(2),
                        KeyCode::Down => Some(3),
                        _ => None,
                    };
                    match question.multi_select_mode {
                        true => match (curr_index, key) {
                            (0, KeyCode::Down)
                            | (1, KeyCode::Right)
                            | (2, KeyCode::Left)
                            | (3, KeyCode::Up) => Some(4),
                            _ => default_index_result,
                        },
                        false => default_index_result,
                    }
                })),
                !is_host,
            ),
            timer: Timer::new(Duration::new(question.time_to_answer as u64, 0)),
            question: question.question,
            chosen_answers_mask: repeat_n(false, 4).collect(),
            is_host,
            answers: question.answers,
        }
    }
}
impl Component for AnsweringQuizQuestionScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        if self.is_host {
            return Ok(None);
        }
        self.form.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::ChooseAnswer { answer_index } => Ok(Some(Action::SendAnswer {
                answer: Answer::QuizSingleChoice(answer_index),
                remaining_time: self.timer.remaining(),
            })),
            Action::ToggleAnswer { answer_index } => {
                self.chosen_answers_mask[answer_index] = !self.chosen_answers_mask[answer_index];
                Ok(Some(Action::Handled))
            }
            Action::FormSubmit => {
                let chosen_answers_indexes: Vec<usize> = self
                    .chosen_answers_mask
                    .iter()
                    .enumerate()
                    .filter_map(|(index, is_correct)| is_correct.then_some(index))
                    .collect();

                if chosen_answers_indexes.is_empty() {
                    return Ok(Some(Action::Alert(
                        "You must choose at least one answer!".to_string(),
                        AlertKind::Warning,
                    )));
                }

                Ok(Some(Action::SendAnswer {
                    answer: Answer::QuizMultipleChoice(chosen_answers_indexes),
                    remaining_time: self.timer.remaining(),
                }))
            }
            _ => Ok(None),
        }
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.timer.tick(1000);

        let answer_space_width = (0.9 * 0.25 * area.width as f32).ceil() as u16;
        let max_answer_height = min(
            self.answers
                .iter()
                .map(|answer| answer.calc_line_count(answer_space_width))
                .max()
                .unwrap_or(1),
            3,
        ) + 4;

        let [question_layout, timer_layout, button_layout] = Layout::vertical(vec![
            Constraint::Length((QUESTION_MAX_LINES * 2) + QUESTION_MAX_LINES - 1),
            Constraint::Length(3),
            Constraint::Max(19),
        ])
        .flex(Flex::Center)
        .spacing(1)
        .areas(area);

        let selected_block = Block::bordered()
            .border_type(BorderType::Double)
            .title("SELECTED")
            .fg(WHITE);

        let [button_layout] = Layout::horizontal(vec![Constraint::Percentage(90)])
            .flex(Flex::Center)
            .areas(button_layout);

        let [left_and_right_q_layout] =
            Layout::vertical(vec![Constraint::Length(max_answer_height)])
                .flex(Flex::Center)
                .areas(button_layout);
        let left_and_right_q_raw_layout =
            Layout::horizontal(vec![Constraint::Percentage(25), Constraint::Percentage(25)])
                .flex(Flex::SpaceBetween)
                .areas::<2>(left_and_right_q_layout);
        let left_and_right_q_layout =
            left_and_right_q_raw_layout.map(|area| selected_block.inner(area));

        let [top_and_bottom_q_layout] = Layout::horizontal(vec![Constraint::Percentage(25)])
            .flex(Flex::Center)
            .areas(button_layout);
        let top_and_bottom_q_raw_layout = Layout::vertical(vec![
            Constraint::Length(max_answer_height),
            Constraint::Length(3),
            Constraint::Length(max_answer_height),
        ])
        .flex(Flex::SpaceBetween)
        .spacing(1)
        .areas::<3>(top_and_bottom_q_layout);
        let [top_q_layout, .., bottom_q_layout] =
            top_and_bottom_q_raw_layout.map(|area| selected_block.inner(area));
        let [confirm_button_layout] = Layout::horizontal(vec![Constraint::Percentage(75)])
            .flex(Flex::Center)
            .areas(top_and_bottom_q_raw_layout[1]);

        let timer_paragraph = timer_component(&self.timer);

        let button_layout: Vec<Rect> = [top_q_layout]
            .into_iter()
            .chain(left_and_right_q_layout)
            .chain([bottom_q_layout])
            .chain([confirm_button_layout])
            .collect();

        render_question(frame, question_layout, &self.question)?;
        frame.render_widget(timer_paragraph, timer_layout);

        for layout in [
            top_and_bottom_q_raw_layout[0],
            left_and_right_q_raw_layout[0],
            left_and_right_q_raw_layout[1],
            top_and_bottom_q_raw_layout[2],
        ]
        .into_iter()
        .zip(&self.chosen_answers_mask)
        .filter_map(|(layout, is_selected)| is_selected.then_some(layout))
        {
            frame.render_widget(&selected_block, layout);
        }
        self.form.draw(frame, button_layout);

        Ok(())
    }
}

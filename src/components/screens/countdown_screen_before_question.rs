use std::time::Duration;

use color_eyre::Result;

use ratatui::{layout::Flex, prelude::*};

use crate::{
    components::{
        ascii_font_generator::{AsciiFontGenerator, BLOCK_FONT_HEIGHT, TINY_FONT_HEIGHT},
        Component,
    },
    structs::partial_question_list::QuestionVariant,
    styles::{LIGHT_BLUE, WHITE},
    utils::{question_constants::QUESTION_COUNTDOWN_TIME_SECONDS, timer::Timer},
};

pub struct CountdownScreen {
    timer: Timer,
    question_type_text: String,
}

impl CountdownScreen {
    pub fn new(data: QuestionVariant) -> Self {
        Self {
            timer: Timer::new(Duration::new(QUESTION_COUNTDOWN_TIME_SECONDS, 0)),
            question_type_text: (match data {
                QuestionVariant::QuizSingleChoice => "single choice".to_string(),
                QuestionVariant::QuizMultipleChoice => "multiple choice".to_string(),
                QuestionVariant::TrueFalse => "true/false".to_string(),
            }) + " question next...",
        }
    }
}

impl Component for CountdownScreen {
    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.timer.tick(1000);

        let [countdown_layout, question_type_layout] = Layout::vertical(vec![
            Constraint::Length(BLOCK_FONT_HEIGHT as u16),
            Constraint::Length(TINY_FONT_HEIGHT as u16),
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

        if self.timer.is_done() {
            // TODO: change mode? only for host? (is_host field is inside AnsweringQuestionType instance)
        }

        let mut countdown = AsciiFontGenerator::block(
            self.timer.remaining().as_secs().to_string(),
            Alignment::Center,
            WHITE,
        );
        let mut question_type_text = AsciiFontGenerator::tiny(
            self.question_type_text.clone(),
            Alignment::Center,
            LIGHT_BLUE,
        );

        countdown.draw(frame, countdown_layout);
        question_type_text.draw(frame, question_type_layout);

        Ok(())
    }
}

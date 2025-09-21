use std::iter::repeat;

use color_eyre::Result;
use ratatui::{layout::Flex, prelude::*, widgets::Paragraph};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::{AsciiFontGenerator, BLOCK_FONT_HEIGHT, TINY_FONT_HEIGHT},
        button::{Button, ButtonStyleKind},
        form::Form,
        Component,
    },
    styles::{LIGHT_BLUE, WHITE},
};

use super::join::JoinScreenData;

pub struct Home {
    form: Form,
}

impl Default for Home {
    fn default() -> Self {
        Self {
            form: Form::new(
                vec![
                    Box::new(Button::new(
                        "🔗 Join existing game".to_string(),
                        Box::new(|_| {
                            Ok(Some(Action::ChangeMode(
                                Mode::Join,
                                ModeData::JoinScreenData(JoinScreenData { error_text: None }),
                            )))
                        }),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                    Box::new(Button::new(
                        "🌐 Host new game".to_string(),
                        Box::new(|_| Ok(Some(Action::ChangeMode(Mode::Host, ModeData::NoData)))),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                    Box::new(Button::new(
                        "🔨 Create new question set".to_string(),
                        Box::new(|_| {
                            Ok(Some(Action::ChangeMode(
                                Mode::QuestionSetCreate,
                                ModeData::NoData,
                            )))
                        }),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                    Box::new(Button::new(
                        "📝 Edit question set".to_string(),
                        Box::new(|_| {
                            Ok(Some(Action::ChangeMode(
                                Mode::QuestionSetEdit,
                                ModeData::NoData,
                            )))
                        }),
                        ButtonStyleKind::Filled,
                        WHITE,
                        None,
                    )),
                ],
                None,
                true,
            ),
        }
    }
}

impl Component for Home {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [_, welcome_text_layout, subheading_layout, button_layout, _] = Layout::vertical(vec![
            Constraint::Fill(1),
            Constraint::Length(9),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Fill(1),
        ])
        .spacing(2)
        .areas(area);
        let [welcome_prefix_layout, clihoot_text_layout] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16),
            Constraint::Length(BLOCK_FONT_HEIGHT as u16),
        ])
        .spacing(1)
        .areas(welcome_text_layout);
        let button_layout = Layout::horizontal(repeat(Constraint::Percentage(20)).take(4))
            .flex(Flex::SpaceAround)
            .split(button_layout);
        let subheading = Paragraph::new("Please continue to one of the sections below")
            .bold()
            .centered();
        let mut welcome_prefix =
            AsciiFontGenerator::tiny("Welcome to".to_string(), Alignment::Center, LIGHT_BLUE);
        let mut clihoot_text =
            AsciiFontGenerator::block("Clihoot!".to_string(), Alignment::Center, WHITE);

        welcome_prefix.draw(frame, welcome_prefix_layout);
        clihoot_text.draw(frame, clihoot_text_layout);
        frame.render_widget(subheading, subheading_layout);
        self.form.draw(frame, button_layout.to_vec());

        Ok(())
    }
}

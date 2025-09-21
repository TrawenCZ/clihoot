use ratatui::{
    layout::{Alignment, Constraint, Flex, Layout},
    widgets::Paragraph,
};
use serde::{Deserialize, Serialize};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::AsciiFontGenerator,
        button::{Button, ButtonStyleKind},
        form::Form,
        Component,
    },
    styles::WHITE,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ErrorScreenData {
    pub error: String,
}
pub struct ErrorScreen {
    error: String,
    form: Form,
}

impl ErrorScreen {
    pub fn new(data: ErrorScreenData) -> Self {
        let button = Button::new(
            "Go to the main screen".into(),
            Box::new(|_| Ok(Some(Action::ChangeMode(Mode::Home, ModeData::NoData)))),
            ButtonStyleKind::Filled,
            WHITE,
            None,
        );

        Self {
            error: data.error,
            form: Form::new(vec![Box::new(button)], None, true),
        }
    }
}

impl Component for ErrorScreen {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> color_eyre::eyre::Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    fn draw(
        &mut self,
        frame: &mut ratatui::Frame,
        area: ratatui::prelude::Rect,
    ) -> color_eyre::eyre::Result<()> {
        let [header_layout, subheader_layout, reason_layout, button_layout] =
            Layout::vertical(vec![
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(3),
            ])
            .spacing(1)
            .flex(Flex::Center)
            .areas(area);

        AsciiFontGenerator::tiny("Whoops!".into(), ratatui::layout::Alignment::Center, WHITE)
            .draw(frame, header_layout)?;

        frame.render_widget(
            Paragraph::new("Something went wrong").alignment(Alignment::Center),
            subheader_layout,
        );

        frame.render_widget(
            Paragraph::new(self.error.clone()).alignment(Alignment::Center),
            reason_layout,
        );

        let button_layout = Layout::horizontal(vec![Constraint::Percentage(30)])
            .flex(Flex::Center)
            .split(button_layout);

        self.form.draw(frame, button_layout.to_vec())?;

        Ok(())
    }
}

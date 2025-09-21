use color_eyre::Result;
use crossterm::event::KeyCode;
use ratatui::{layout::Flex, prelude::*, widgets::Paragraph};

use crate::{
    action::{Action, AlertKind},
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        button::Button,
        form::Form,
        input::Input,
        Component,
    },
    styles::WHITE,
};

pub type SubmitHandler = Box<dyn Fn(&Form) -> Result<Option<Action>>>;

#[derive(Default)]
pub enum FormValidation {
    #[default]
    None,
    OnSubmit(Box<dyn Fn(String) -> Result<(), String>>),
}

pub struct GenericSingleInputScreen {
    form: Form,
    header: String,
    subheader: String,
    submit_handler: SubmitHandler,
    validation: FormValidation,
}

impl GenericSingleInputScreen {
    #[allow(unused)]
    pub fn new(
        header_title: &str,
        sub_header: &str,
        input: Option<Input>,
        button: Button,
        submit_handler: SubmitHandler,
    ) -> Self {
        Self::with_validation(
            header_title,
            sub_header,
            input,
            button,
            submit_handler,
            FormValidation::None,
        )
    }

    pub fn with_validation(
        header_title: &str,
        sub_header: &str,
        input: Option<Input>,
        button: Button,
        submit_handler: SubmitHandler,
        validation: FormValidation,
    ) -> Self {
        Self {
            form: Form::new(
                vec![
                    Box::new(input.unwrap_or(Input::new("".to_string(), None))),
                    Box::new(button),
                ],
                Some(Box::new(|key, num_of_elements, index| match key {
                    KeyCode::Down | KeyCode::Right => Some((index + 1) % num_of_elements),
                    KeyCode::Up | KeyCode::Left => {
                        Some(index.checked_sub(1).unwrap_or(num_of_elements - 1))
                    }
                    _ => None,
                })),
                true,
            ),
            header: header_title.to_string(),
            subheader: sub_header.to_string(),
            submit_handler,
            validation,
        }
    }
}

impl Component for GenericSingleInputScreen {
    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::FormSubmit => {
                if let FormValidation::OnSubmit(validation_fn) = &self.validation {
                    if let Some(input_content) = self.form.get_value(0) {
                        match validation_fn(input_content.clone()) {
                            Ok(_) => {}
                            Err(error_message) => {
                                return Ok(Some(Action::Alert(error_message, AlertKind::Warning)));
                            }
                        }
                    }
                }
                (self.submit_handler)(&self.form)
            }
            _ => Ok(None),
        }
    }

    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [header_layout, subheader_layout, layout_for_inputs] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16), // header
            Constraint::Length(1),                       // subheader
            Constraint::Length(6),                       // input + button (3, 3)
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);
        let [layout_for_inputs] = Layout::horizontal(vec![Constraint::Percentage(20)])
            .flex(Flex::Center)
            .areas(layout_for_inputs);
        let mut header = AsciiFontGenerator::tiny(self.header.clone(), Alignment::Center, WHITE);
        let subheader = Paragraph::new(self.subheader.clone()).bold().centered();
        let layout_for_inputs =
            Layout::vertical(vec![Constraint::Length(3), Constraint::Length(3)])
                .split(layout_for_inputs);
        header.draw(frame, header_layout)?;
        frame.render_widget(subheader, subheader_layout);
        self.form.draw(frame, layout_for_inputs.to_vec())?;
        Ok(())
    }
}

#[allow(dead_code)]
pub fn draw_generic_simple_screen(
    frame: &mut Frame,
    area: Rect,
    header_text: &str,
    subheader_text: &str,
    error_text: Option<String>,
    form: &mut Form,
) -> Result<()> {
    let [header_layout, subheader_layout, layout_for_inputs, error_layout] =
        Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16), // header
            Constraint::Length(1),                       // subheader
            Constraint::Length(6),                       // input + button (3, 3)
            Constraint::Length(1),                       // error message
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

    // render header
    let mut header = AsciiFontGenerator::tiny(header_text.to_string(), Alignment::Center, WHITE);
    header.draw(frame, header_layout)?;

    // render subheader
    let subheader = Paragraph::new(subheader_text).bold().centered();
    frame.render_widget(subheader, subheader_layout);

    // render form
    let [layout_for_inputs] = Layout::horizontal(vec![Constraint::Percentage(20)])
        .flex(Flex::Center)
        .areas(layout_for_inputs);

    let layout_for_inputs = Layout::vertical(vec![Constraint::Length(3), Constraint::Length(3)])
        .split(layout_for_inputs);

    form.draw(frame, layout_for_inputs.to_vec())?;

    // render error message
    if let Some(error_text) = error_text {
        let error = Paragraph::new(error_text)
            .centered()
            .style(Style::default().fg(Color::Red));
        frame.render_widget(error, error_layout);
    }

    Ok(())
}

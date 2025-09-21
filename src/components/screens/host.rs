use std::{cell::RefCell, fs::File, path::PathBuf, rc::Rc};

use color_eyre::eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::palette::material::WHITE,
    widgets::Paragraph,
    Frame,
};
use ratatui_explorer::FileExplorer;

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        button::{Button, ButtonStyleKind},
        form::Form,
        input::Input,
        Component,
    },
    structs::question_list::QuestionList,
    utils::string_utils::StringUtils,
};

use super::host_lobby::HostLobbyData;
pub struct HostScreen {
    form: Form,
    file_explorer: FileExplorer,
    is_file_explorer_open: Rc<RefCell<bool>>,
    selected_file_path: Option<PathBuf>,
    question_list: Option<QuestionList>,
}

impl HostScreen {
    pub fn new() -> Self {
        let is_file_explorer_open = Rc::new(RefCell::new(false));
        let form = Form::new_vertical(
            vec![
                Box::new(Input::new(
                    "Enter server port (or leave it at 8080)".into(),
                    Some("8080".into()),
                )),
                Box::new(Button::new(
                    "Select question list".into(),
                    {
                        let is_file_explorer_open = is_file_explorer_open.clone();
                        Box::new(move |_| {
                            *is_file_explorer_open.borrow_mut() = true;
                            Ok(None)
                        })
                    },
                    ButtonStyleKind::Filled,
                    WHITE,
                    None,
                )),
                Box::new(Button::new(
                    "🌐 Host".into(),
                    Box::new(|_| Ok(Some(Action::FormSubmit))),
                    ButtonStyleKind::Filled,
                    WHITE,
                    None,
                )),
            ],
            None,
            true,
        );

        Self {
            form,
            file_explorer: FileExplorer::new().unwrap(),
            is_file_explorer_open,
            selected_file_path: None,
            question_list: None,
        }
    }

    fn render_file_info(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let file_text = match (self.selected_file_path.as_ref(), &self.question_list) {
            (None, _) => "ℹ  No file selected".to_string(),
            (Some(_), None) => "Could not load questions from file"
                .to_string()
                .warningify_msg_utf(),
            (Some(_), Some(question_list)) => {
                format!(
                    "🎉 Successfully loaded {} questions!",
                    question_list.questions.len(),
                )
            }
        };

        let paragraph = Paragraph::new(file_text).alignment(Alignment::Center);
        frame.render_widget(paragraph, area);
        Ok(())
    }

    fn render_form(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [header_layout, form_layout] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16),
            Constraint::Length(13),
        ])
        .flex(Flex::Center)
        .spacing(2)
        .areas(area);

        let mut header = AsciiFontGenerator::tiny("Host a game".into(), Alignment::Center, WHITE);

        header.draw(frame, header_layout)?;

        let [form_layout] = Layout::horizontal(vec![Constraint::Percentage(30)])
            .flex(Flex::Center)
            .areas(form_layout);

        let [input1_layout, button1_layout, file_info_layout, button2_layout] =
            Layout::vertical(vec![
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(3),
            ])
            .spacing(1)
            .areas(form_layout);

        self.form
            .draw(frame, vec![input1_layout, button1_layout, button2_layout])?;

        self.render_file_info(frame, file_info_layout)?;

        Ok(())
    }

    fn close_file_explorer(&mut self) {
        *self.is_file_explorer_open.borrow_mut() = false;
    }

    fn on_submit(&mut self) -> Result<Option<Action>> {
        if let Some(question_list) = &self.question_list {
            let port = self.form.get_value(0).unwrap_or_default();
            if port.is_empty() {
                return Ok(None);
            }

            Ok(Some(Action::ChangeMode(
                Mode::HostLobby,
                ModeData::HostLobbyData(HostLobbyData {
                    port,
                    question_list: question_list.clone(),
                }),
            )))
        } else {
            Ok(Some(Action::Alert(
                "You need to select a valid question list".to_string(),
                AlertKind::Warning,
            )))
        }
    }

    fn on_file_selected(&mut self) {
        self.close_file_explorer();
        let file_path = self.file_explorer.current().path();
        self.selected_file_path = Some(file_path.clone());

        match File::open(file_path) {
            Ok(reader) => match serde_json::from_reader(reader) {
                Ok(question_list) => {
                    self.question_list = Some(question_list);
                }
                Err(_) => {
                    self.question_list = None;
                }
            },
            Err(_) => {
                self.question_list = None;
            }
        }
    }
}

impl Default for HostScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for HostScreen {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        let is_file_explorer_open = *self.is_file_explorer_open.borrow();
        match key {
            // close file explorer on Esc
            KeyEvent {
                code: KeyCode::Esc, ..
            } if is_file_explorer_open => {
                self.close_file_explorer();
                Ok(None)
            }
            // if enter is pressed, the file explorer is open, and the selected item is a file
            // close the file explorer and set the selected file path
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } if is_file_explorer_open && !self.file_explorer.current().is_dir() => {
                self.on_file_selected();
                Ok(None)
            }
            // if file explorer is open, let it handle the key event
            _ if is_file_explorer_open => {
                self.file_explorer.handle(&Event::Key(key))?;
                Ok(None)
            }
            // otherwise, let the form handle the key event
            _ => self.form.handle_key_event(key),
        }
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        if action == Action::FormSubmit {
            return self.on_submit();
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let is_file_explorer_open = *self.is_file_explorer_open.borrow();
        match is_file_explorer_open {
            true => {
                frame.render_widget(&self.file_explorer.widget(), area);
                Ok(())
            }
            false => self.render_form(frame, area),
        }
    }
}

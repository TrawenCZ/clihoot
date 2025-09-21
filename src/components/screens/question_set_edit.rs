use std::{cell::RefCell, fs::File, path::PathBuf, rc::Rc};

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        button::{Button, ButtonStyleKind},
        form::{FocusableComponent, Focusables, Form},
        input::Input,
        Component,
    },
    structs::{mode_data::QuestionConfigureStruct, question_list::QuestionList},
    styles::WHITE,
};

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{layout::Flex, prelude::*, widgets::*};
use ratatui_explorer::FileExplorer;

use super::question_configure::QuestionKindPure;

pub struct QuestionSetEdit {
    selected_file_path: Option<PathBuf>,
    file_explorer: FileExplorer,
    is_file_explorer_open: Rc<RefCell<bool>>,
    question_list: Option<QuestionList>,
    form: Form,
}

impl QuestionSetEdit {
    pub fn new(selected_file_path: Option<PathBuf>) -> Self {
        let is_file_explorer_open = Rc::new(RefCell::new(false));
        Self {
            selected_file_path,
            file_explorer: FileExplorer::new().unwrap(),
            question_list: None,
            form: Form::new_vertical(
                Self::create_core_form_elems(&is_file_explorer_open),
                None,
                true,
            ),
            is_file_explorer_open,
        }
    }

    fn create_core_form_elems(is_file_explorer_open: &Rc<RefCell<bool>>) -> Focusables {
        vec![
            Box::new(Button::new(
                "🔎 Choose question set file".to_string(),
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
                "▶ Continue".to_string(),
                Box::new(|_| Ok(Some(Action::FormSubmit))),
                ButtonStyleKind::Filled,
                WHITE,
                None,
            )),
        ]
    }

    fn render_file_info(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let file_text = match (self.selected_file_path.as_ref(), &self.question_list) {
            (None, _) => "ℹ  No file selected yet".to_string(),
            (Some(_), None) => "⚠️ Could not load questions from file".to_string(),
            (Some(_), Some(question_list)) => {
                format!(
                    "🎉 Successfully loaded {} questions from '{}'",
                    question_list.questions.len(),
                    question_list.title
                )
            }
        };

        let paragraph = Paragraph::new(file_text).alignment(Alignment::Center);
        frame.render_widget(paragraph, area);
        Ok(())
    }

    fn close_file_explorer(&mut self) {
        *self.is_file_explorer_open.borrow_mut() = false;
    }

    fn on_file_selected(&mut self) -> Option<Action> {
        self.close_file_explorer();
        let file_path = self.file_explorer.current().path();
        self.selected_file_path = Some(file_path.clone());

        match File::open(file_path) {
            Ok(reader) => match serde_json::from_reader::<_, QuestionList>(reader) {
                Ok(question_list) => {
                    let question_set_title = question_list.title.clone();
                    self.question_list = Some(question_list);

                    let mut core_form_elems =
                        Self::create_core_form_elems(&self.is_file_explorer_open);
                    core_form_elems.insert(
                        1,
                        Box::new(Input::new(
                            "Question set title".to_string(),
                            Some(question_set_title),
                        )) as Box<dyn FocusableComponent>,
                    );

                    self.form = Form::new_vertical(core_form_elems, None, true);

                    Some(Action::Handled)
                }
                Err(why) => {
                    self.question_list = None;
                    Some(Action::Alert(why.to_string(), AlertKind::Error))
                }
            },
            Err(why) => {
                self.question_list = None;
                Some(Action::Alert(why.to_string(), AlertKind::Error))
            }
        }
    }
}

impl Component for QuestionSetEdit {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        let is_file_explorer_open = *self.is_file_explorer_open.borrow();
        match key {
            // close file explorer on Esc
            KeyEvent {
                code: KeyCode::Esc, ..
            } if *self.is_file_explorer_open.borrow() => {
                self.close_file_explorer();
                Ok(Some(Action::Handled))
            }
            // if enter is pressed, the file explorer is open, and the selected item is a file
            // close the file explorer and set the selected file path
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } if is_file_explorer_open && !self.file_explorer.current().is_dir() => {
                self.on_file_selected();
                Ok(Some(Action::Handled))
            }
            // if file explorer is open, let it handle the key event
            _ if is_file_explorer_open => {
                self.file_explorer.handle(&Event::Key(key))?;
                Ok(Some(Action::Handled))
            }
            // otherwise, let the form handle the key event
            _ => self.form.handle_key_event(key),
        }
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::FormSubmit => match &self.question_list {
                Some(question_list) => {
                    let form_values = self.form.get_values();
                    let title = form_values
                        .get("Question set title")
                        .unwrap_or(&question_list.title);

                    Ok(Some(Action::ChangeMode(
                        Mode::QuestionConfigure,
                        ModeData::QuestionConfigureData(QuestionConfigureStruct {
                            question_list: QuestionList {
                                title: title.clone(),
                                questions: question_list.questions.clone(),
                            },
                            curr_question_index: 0,
                            default_question_type: QuestionKindPure::Quiz,
                        }),
                    )))
                }
                None => Ok(Some(Action::Alert(
                    "You need to load valid question set file first!".to_string(),
                    AlertKind::Warning,
                ))),
            },
            _ => Ok(None),
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        if *self.is_file_explorer_open.borrow() {
            frame.render_widget(&self.file_explorer.widget(), area);
            return Ok(());
        }

        let [title_layout, content_layout] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16),
            Constraint::Length(16),
        ])
        .flex(Flex::SpaceAround)
        .areas(area);

        let [title_layout] = Layout::horizontal(vec![Constraint::Percentage(90)])
            .flex(Flex::Center)
            .areas(title_layout);

        let [choose_file_button_layout, status_text_layout, title_input_layout, continue_button_layout] =
            Layout::vertical(vec![
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(if self.question_list.is_some() { 3 } else { 0 }),
                Constraint::Length(3),
            ])
            .flex(Flex::SpaceAround)
            .areas(content_layout);

        let [[choose_file_button_layout], [title_input_layout], [continue_button_layout]] = [
            choose_file_button_layout,
            title_input_layout,
            continue_button_layout,
        ]
        .map(|layout| {
            Layout::horizontal(vec![Constraint::Length(40)])
                .flex(Flex::Center)
                .areas(layout)
        });

        AsciiFontGenerator::tiny(
            "Edit existing question set".to_string(),
            Alignment::Center,
            WHITE,
        )
        .draw(frame, title_layout)?;

        self.render_file_info(frame, status_text_layout)?;

        self.form.draw(
            frame,
            if self.question_list.is_some() {
                vec![
                    choose_file_button_layout,
                    title_input_layout,
                    continue_button_layout,
                ]
            } else {
                vec![choose_file_button_layout, continue_button_layout]
            },
        )?;

        Ok(())
    }
}

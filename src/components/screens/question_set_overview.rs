use std::{cell::RefCell, fs::File, iter::repeat_n, path::PathBuf, rc::Rc};

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::TINY_FONT_HEIGHT,
        button::{Button, ButtonStyleKind},
        form::{FocusableComponent, Focusables, Form},
        input::Validation,
        key_legend::KeyLegend,
        modal::Modal,
        multiline_tiny_ascii_text::MultiLineTinyAsciiText,
        numeric_input::NumericInput,
        Component,
    },
    structs::{
        mode_data::QuestionConfigureStruct,
        question_list::{QuestionList, QuestionType, QuizQuestion, TrueOrFalseQuestion},
    },
    styles::{
        DARK_GRAY, LIGHT_BLUE, LIGHT_GRAY, LIGHT_GREEN, LIGHT_YELLOW, ORANGE, PINK, PURPLE, WHITE,
        YELLOW,
    },
    traits::focus::Focus,
    utils::{
        question_constants::QUIZ_QUESTION_CHAR_ARRAY,
        string_utils::{question_char_to_color, StringUtils},
    },
};

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::{layout::Flex, prelude::*, widgets::*};
use ratatui_explorer::{FileExplorer, Theme};
use serde::{Deserialize, Serialize};
use strum::FromRepr;
use tui_scrollview::{ScrollView, ScrollViewState};

#[derive(FromRepr)]
#[repr(u8)]
enum FormAction {
    Save = 0,
    EditQuestion = 1,
    BackToHome = 2,
}

#[derive(Copy, Clone)]
enum ScrollableViewFocusState {
    Standby,
    Active,
}

#[derive(PartialEq, Eq)]
enum FileOverwriteState {
    NotNeeded,
    ShouldAsk,
    Allowed,
}

#[derive(Copy, Clone)]
enum FocusTarget {
    QuestionScrollableView(ScrollableViewFocusState),
    Form,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct QuestionSetOverviewData {
    pub question_list: QuestionList,
    pub file_path: Option<PathBuf>,
}

pub struct QuestionSetOverview {
    question_list: QuestionList,
    form: Form,
    scroll_view_state: ScrollViewState,
    focus_target: FocusTarget,
    file_path: Option<PathBuf>,
    file_explorer: FileExplorer,
    is_file_explorer_open: Rc<RefCell<bool>>,
    show_back_to_home_confirmation: bool,
    file_overwrite_state: FileOverwriteState,
}

impl QuestionSetOverview {
    #[allow(unused)]
    pub fn new(
        QuestionSetOverviewData {
            question_list,
            file_path,
        }: QuestionSetOverviewData,
    ) -> Self {
        let question_list_len = question_list.questions.len();
        let is_file_explorer_open = Rc::new(RefCell::new(false));
        let explorer_theme = Theme::default()
            .with_title_top(|_| {
                Line::from(" Choose the directory where the question set will be stored. ")
            })
            .with_title_bottom(|fe| {
                vec![
                    Span::raw(" SHIFT + S").bold(),
                    Span::raw(" | Choose currently opened directory: '"),
                    Span::raw(fe.cwd().as_path().to_str().unwrap_or_default().to_string()).bold(),
                    Span::raw("' "),
                ]
                .into()
            })
            .with_block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .with_highlight_item_style(Style::default().fg(DARK_GRAY).add_modifier(Modifier::BOLD))
            .with_highlight_dir_style(Style::default().fg(PINK).add_modifier(Modifier::BOLD))
            .with_highlight_symbol("> ");

        Self {
            question_list,
            form: Self::create_form(
                is_file_explorer_open.clone(),
                file_path.is_some(),
                None,
                question_list_len,
            ),
            scroll_view_state: ScrollViewState::default(),
            focus_target: FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Standby),
            file_path,
            file_explorer: FileExplorer::with_theme(explorer_theme).unwrap(),
            is_file_explorer_open,
            show_back_to_home_confirmation: false,
            file_overwrite_state: FileOverwriteState::NotNeeded,
        }
    }

    fn create_form(
        is_file_explorer_open: Rc<RefCell<bool>>,
        file_path_is_some: bool,
        edit_index_init: Option<usize>,
        question_count: usize,
    ) -> Form {
        let focusables: Focusables = vec![
            Box::new(NumericInput::with_validation(
                "Question index to edit".to_string(),
                Some(edit_index_init.unwrap_or(1)),
                Validation::Active(Box::new(move |value| {
                    let error_msg = format!("Index range [{}, {}]", 1, question_count);
                    let numeric_value = value.parse::<usize>().map_err(|_| error_msg.clone())?;
                    if !(1..=question_count).contains(&numeric_value) {
                        return Err(error_msg);
                    }
                    Ok(value)
                })),
            )),
            Box::new(Button::new(
                "📝 Edit".to_string(),
                Box::new(|_| {
                    Ok(Some(Action::FormSubmitWithId(
                        FormAction::EditQuestion as u8,
                    )))
                }),
                ButtonStyleKind::Outlined,
                WHITE,
                None,
            )),
            Box::new(Button::new(
                "🏠 Back to home".to_string(),
                Box::new(|_| Ok(Some(Action::FormSubmitWithId(FormAction::BackToHome as u8)))),
                ButtonStyleKind::Outlined,
                WHITE,
                None,
            )),
            Box::new(Button::new(
                "📂 Choose output directory".to_string(),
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
        ];

        let save_button: Box<dyn FocusableComponent> = Box::new(Button::new(
            "💾 Save".to_string(),
            Box::new(|_| Ok(Some(Action::FormSubmitWithId(FormAction::Save as u8)))),
            ButtonStyleKind::Filled,
            LIGHT_GREEN,
            Some(WHITE),
        ));

        Form::new(
            focusables
                .into_iter()
                .chain(if file_path_is_some {
                    vec![save_button]
                } else {
                    vec![]
                })
                .collect::<Focusables>(),
            None,
            false,
        )
    }

    fn format_question(question: &QuestionType, question_index: usize) -> (Line, Line) {
        let (
            question_string,
            question_type,
            time_to_answer,
            multi_select_mode,
            correct_answer,
            answers,
        ) = match question {
            QuestionType::Quiz(QuizQuestion {
                question,
                time_to_answer,
                answers,
                multi_select_mode,
            }) => (
                question,
                "quiz",
                time_to_answer.to_string(),
                Some(multi_select_mode),
                answers
                    .iter()
                    .zip(QUIZ_QUESTION_CHAR_ARRAY)
                    .filter_map(
                        |((_, is_correct), char)| {
                            if *is_correct {
                                Some(char)
                            } else {
                                None
                            }
                        },
                    )
                    .collect::<String>(),
                Line::from(
                    [Span::raw(" ╰─❯ ".to_string())]
                        .into_iter()
                        .chain(
                            answers
                                .iter()
                                .zip(QUIZ_QUESTION_CHAR_ARRAY)
                                .flat_map(|((answer, _), q_char)| {
                                    vec![
                                        Span::raw(q_char.to_string())
                                            .fg(question_char_to_color(q_char)),
                                        Span::raw(format!(": '{answer}' ")),
                                    ]
                                })
                                .collect::<Vec<Span>>(),
                        )
                        .collect::<Vec<Span>>(),
                ),
            ),
            QuestionType::TrueFalse(TrueOrFalseQuestion {
                question,
                time_to_answer,
                correct_answer,
            }) => (
                question,
                "true/false",
                time_to_answer.to_string(),
                None,
                correct_answer.to_string(),
                Line::raw(""),
            ),
        };

        let is_quiz_question = matches!(question, QuestionType::Quiz(_));
        let type_color = if is_quiz_question { PINK } else { PURPLE };
        let correct_answer_spans = if is_quiz_question {
            correct_answer
                .chars()
                .enumerate()
                .flat_map(|(index, character)| {
                    let output =
                        Span::raw(character.to_string()).fg(question_char_to_color(character));
                    if index > 0 {
                        vec![Span::raw(", "), output]
                    } else {
                        vec![output]
                    }
                })
                .collect::<Vec<Span>>()
        } else {
            vec![Span::raw(correct_answer)]
        };
        let title_spans: Vec<Span> = vec![
            Span::raw(format!("({})", question_index + 1)).fg(LIGHT_GRAY),
            Span::raw(format!(" \"{question_string}\" ")).fg(type_color),
            Span::raw("[type: "),
            Span::raw(format!("'{question_type}'")).fg(type_color),
            Span::raw(format!(", time to answer: '{time_to_answer}s', ")),
            Span::raw(if let Some(true) = multi_select_mode {
                "multi-select"
            } else {
                ""
            })
            .fg(ORANGE),
            Span::raw(if let Some(true) = multi_select_mode {
                ", "
            } else {
                ""
            }),
            Span::raw("correct: '"),
        ]
        .into_iter()
        .chain(correct_answer_spans)
        .chain([Span::raw("']")])
        .collect();

        (Line::from(title_spans).bold(), answers)
    }

    fn close_file_explorer(&mut self) {
        *self.is_file_explorer_open.borrow_mut() = false;
    }

    fn on_save(&mut self) -> Option<Action> {
        match &self.file_path {
            Some(file_path) => {
                if file_path.exists() && self.file_overwrite_state == FileOverwriteState::NotNeeded
                {
                    self.file_overwrite_state = FileOverwriteState::ShouldAsk;
                    return Some(Action::Handled);
                }

                let file_res = match self.file_overwrite_state {
                    FileOverwriteState::NotNeeded => File::create_new(file_path),
                    FileOverwriteState::Allowed => File::create(file_path),
                    _ => return None,
                };

                match file_res {
                    Ok(buffer) => {
                        if let Err(why) = serde_json::to_writer(buffer, &self.question_list) {
                            return Some(Action::Alert(why.to_string(), AlertKind::Error));
                        }
                        Some(Action::Alert(
                            format!(
                                "File saved successfuly to '{}'",
                                file_path.to_str().unwrap_or_default()
                            ),
                            AlertKind::Success,
                        ))
                    }
                    Err(why) => Some(Action::Alert(why.to_string(), AlertKind::Error)),
                }
            }
            None => None,
        }
    }

    fn on_dir_selected(&mut self) -> Option<Action> {
        self.close_file_explorer();
        let file_path = self.file_explorer.cwd().join(
            self.question_list
                .title
                .to_ascii_lowercase()
                .replace(' ', "_")
                + ".json",
        );
        self.file_path = Some(file_path.clone());

        self.form = Self::create_form(
            self.is_file_explorer_open.clone(),
            true,
            self.form
                .get_values()
                .get("Question index to edit")
                .map(|val| {
                    val.parse::<usize>()
                        .expect("This is numeric input value and it should be numeric.")
                }),
            self.question_list.questions.len(),
        );

        Some(Action::Handled)
    }
}

impl Component for QuestionSetOverview {
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<Option<Action>> {
        if self.file_overwrite_state == FileOverwriteState::ShouldAsk {
            match key.code {
                KeyCode::Char('Y') | KeyCode::Char('y') => {
                    self.file_overwrite_state = FileOverwriteState::Allowed;
                    return Ok(self.on_save());
                }
                KeyCode::Char('N') | KeyCode::Char('n') | KeyCode::Esc => {
                    self.file_overwrite_state = FileOverwriteState::NotNeeded;
                }
                _ => (),
            };
            return Ok(Some(Action::Handled));
        }

        let is_file_explorer_open = *self.is_file_explorer_open.borrow();

        Ok(
            match (
                key,
                self.focus_target,
                is_file_explorer_open,
                self.show_back_to_home_confirmation,
            ) {
                (key, _, _, true) => match key.code {
                    KeyCode::Char('Y') | KeyCode::Char('y') => {
                        Some(Action::ChangeMode(Mode::Home, ModeData::NoData))
                    }
                    KeyCode::Char('N') | KeyCode::Char('n') => {
                        self.show_back_to_home_confirmation = false;
                        Some(Action::Handled)
                    }
                    _ => Some(Action::Handled),
                },
                (
                    KeyEvent {
                        code: KeyCode::Char('S') | KeyCode::Char('s'),
                        modifiers: KeyModifiers::SHIFT,
                        ..
                    },
                    _,
                    true,
                    _,
                ) => self.on_dir_selected(),
                (key, _, true, _) => {
                    self.file_explorer.handle(&Event::Key(key))?;
                    Some(Action::Handled)
                }
                (
                    key,
                    FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Active),
                    _,
                    _,
                ) => match key {
                    KeyEvent {
                        code: KeyCode::Down,
                        ..
                    } => {
                        self.scroll_view_state.scroll_down();
                        Some(Action::Handled)
                    }
                    KeyEvent {
                        code: KeyCode::Up, ..
                    } => {
                        self.scroll_view_state.scroll_up();
                        Some(Action::Handled)
                    }
                    KeyEvent {
                        code: KeyCode::Esc | KeyCode::Enter,
                        ..
                    } => {
                        self.focus_target =
                            FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Standby);
                        Some(Action::Handled)
                    }
                    _ => None,
                },
                (
                    KeyEvent {
                        code: KeyCode::Char('e') | KeyCode::Char('E'),
                        ..
                    },
                    FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Standby),
                    _,
                    _,
                ) => {
                    self.focus_target =
                        FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Active);
                    Some(Action::Handled)
                }
                (key, focus_target, _, _) => match self.form.handle_key_event(key)? {
                    Some(action) => Some(action),
                    None => match key.code {
                        KeyCode::Up | KeyCode::Down => {
                            self.focus_target = if matches!(focus_target, FocusTarget::Form) {
                                self.form.blur();
                                FocusTarget::QuestionScrollableView(
                                    ScrollableViewFocusState::Standby,
                                )
                            } else {
                                self.form.focus();
                                FocusTarget::Form
                            };
                            Some(Action::Handled)
                        }
                        _ => None,
                    },
                },
            },
        )
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::FormSubmitWithId(form_action) => match FormAction::from_repr(form_action) {
                Some(FormAction::Save) => Ok(self.on_save()),
                Some(FormAction::EditQuestion) => {
                    match self
                        .form
                        .get_values()
                        .get("Question index to edit")
                        .map(|val| {
                            val.parse::<usize>()
                                .expect("This is numeric input value and it should be numeric.")
                        }) {
                        Some(index)
                            if index.checked_sub(1).is_some()
                                && (index - 1) < self.question_list.questions.len() =>
                        {
                            Ok(Some(Action::ChangeMode(
                                Mode::QuestionConfigure,
                                ModeData::QuestionConfigureData(QuestionConfigureStruct {
                                    question_list: self.question_list.clone(),
                                    curr_question_index: index - 1,
                                    ..Default::default()
                                }),
                            )))
                        }
                        Some(_) => Ok(Some(Action::Alert(
                            format!(
                                "Index out of range! Must be between 1 and {} (inclusive)",
                                self.question_list.questions.len()
                            ),
                            AlertKind::Warning,
                        ))),
                        None => Ok(None),
                    }
                }
                Some(FormAction::BackToHome) => {
                    self.show_back_to_home_confirmation = true;
                    Ok(Some(Action::Handled))
                }
                None => Ok(None),
            },
            _ => Ok(None),
        }
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        if self.question_list.questions.is_empty() {
            frame.render_widget(
                Paragraph::new("There are no questions to show.")
                    .bold()
                    .centered(),
                area,
            );
            return Ok(());
        }

        if *self.is_file_explorer_open.borrow() {
            frame.render_widget(&self.file_explorer.widget(), area);
            return Ok(());
        }

        let row_height: u16 = 2;
        let num_or_rows = self.question_list.questions.len();

        let [layout] = Layout::horizontal(vec![Constraint::Percentage(90)])
            .flex(Flex::Center)
            .areas(area);

        let [title_layout, question_layout, footer_buttons_layout, footer_msg_layout] =
            Layout::vertical(vec![
                Constraint::Length(TINY_FONT_HEIGHT as u16 * 2 + 1),
                Constraint::Fill(1),
                Constraint::Length(3),
                Constraint::Length(1),
            ])
            .vertical_margin(2)
            .spacing(1)
            .flex(Flex::SpaceAround)
            .areas(layout);

        let questions_wrapper_block = Block::bordered()
            .title(" Questions ")
            .bold()
            .title_alignment(Alignment::Center)
            .fg(
                if matches!(self.focus_target, FocusTarget::QuestionScrollableView(_)) {
                    LIGHT_BLUE
                } else {
                    WHITE
                },
            );

        let mut scroll_view = ScrollView::new(Size::new(
            questions_wrapper_block
                .inner(question_layout)
                .width
                .saturating_sub(1),
            num_or_rows as u16 * (row_height + 1),
        ));

        let question_rows_layouts =
            Layout::vertical(repeat_n(Constraint::Length(row_height), num_or_rows))
                .flex(Flex::SpaceBetween)
                .vertical_margin(0)
                .spacing(1)
                .horizontal_margin(1)
                .split(scroll_view.area());

        let question_rows_layouts: Vec<[Rect; 1]> = question_rows_layouts
            .iter()
            .map(|row_layout| {
                Layout::horizontal(vec![Constraint::Percentage(90)])
                    .flex(Flex::Center)
                    .areas(*row_layout)
            })
            .collect();

        let question_preview_layouts: Vec<Rect> = question_rows_layouts
            .iter()
            .map(|[preview_layout]| *preview_layout)
            .collect();

        let footer_form_layout =
            Layout::horizontal([Constraint::Length(30)].into_iter().chain(repeat_n(
                Constraint::Length(35),
                if self.file_path.is_some() { 4 } else { 3 },
            )))
            .flex(Flex::Center)
            .spacing(3)
            .split(footer_buttons_layout)
            .to_vec();

        // TITLE
        MultiLineTinyAsciiText::new(
            format!(
                "Configuring '{}' question set",
                self.question_list.title.trim_to_n_chars(50)
            ),
            2,
        )
        .draw(frame, title_layout)?;

        // QUESTIONS VIEW
        let question_layouts = question_preview_layouts.into_iter().map(|question_layout| {
            Layout::vertical(vec![Constraint::Length(1), Constraint::Length(1)])
                .areas::<2>(question_layout)
        });

        for (index, (question, [title_layout, answer_layout])) in self
            .question_list
            .questions
            .iter()
            .zip(question_layouts)
            .enumerate()
        {
            let (title_line, answer_line) = Self::format_question(question, index);
            scroll_view.render_widget(title_line.centered(), title_layout);
            scroll_view.render_widget(answer_line.centered(), answer_layout);
        }
        frame.render_widget(&questions_wrapper_block, question_layout);

        let [margined_block_layout] = Layout::horizontal(vec![Constraint::Fill(1)])
            .horizontal_margin(2)
            .areas(question_layout);
        match self.focus_target {
            FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Standby) => {
                let paragraph = Paragraph::new("Press 'e' to start scrolling").right_aligned();
                frame.render_widget(paragraph, margined_block_layout);
            }
            FocusTarget::QuestionScrollableView(ScrollableViewFocusState::Active) => {
                let paragraph = Paragraph::new("Press 'Esc' to exit scroll mode").right_aligned();
                frame.render_widget(paragraph, margined_block_layout);
            }
            _ => (),
        }

        scroll_view.render(
            Rect {
                width: questions_wrapper_block.inner(question_layout).width + 1,
                ..questions_wrapper_block.inner(question_layout)
            },
            frame.buffer_mut(),
            &mut self.scroll_view_state,
        );

        // CONTROL BUTTONS
        self.form.draw(frame, footer_form_layout)?;

        if let Some(Some(output_path)) = self.file_path.as_ref().map(|path_buf| path_buf.to_str()) {
            frame.render_widget(
                Paragraph::new(format!("ℹ  Output path: '{output_path}'"))
                    .dim()
                    .centered(),
                footer_msg_layout,
            );
        }

        if self.show_back_to_home_confirmation {
            Modal::new(
                "Are you sure you want to exit?".to_string(),
                Some(
                    Paragraph::new(
                        "Any unsaved changes will be lost."
                            .to_string()
                            .warningify_msg_utf(),
                    )
                    .fg(YELLOW)
                    .centered()
                    .wrap(Wrap { trim: true }),
                ),
                Some(6),
                KeyLegend::default(),
            )
            .draw(frame, area)?;
        }

        if self.file_overwrite_state == FileOverwriteState::ShouldAsk {
            Modal::new(
                "File already exists. Do you want to overwrite it?"
                    .to_string()
                    .warningify_msg_utf(),
                Some(
                    Paragraph::new(
                        "This action results in losing \nall the current data in the file!",
                    )
                    .fg(LIGHT_YELLOW)
                    .centered()
                    .block(Block::new().padding(Padding::vertical(1))),
                ),
                Some(6),
                KeyLegend::default(),
            )
            .draw(frame, area)?;
        }

        Ok(())
    }
}

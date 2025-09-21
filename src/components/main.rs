use std::{cell::RefCell, cmp::max, rc::Rc};

use crate::{
    action::{Action, AlertKind},
    app::{Mode, ModeData},
    structs::{
        mode_data::QuestionConfigureStruct,
        question_list::{
            QuestionList, TITLE_AND_USERNAME_AND_QUESTION_PATTERN, TITLE_LENGTH_LIMIT,
        },
    },
    styles::{DARK_BLUE, LIGHT_GREEN, RED, WHITE, YELLOW},
    tui::Event,
    utils::string_utils::StringUtils,
};

use super::{
    button::{Button, ButtonStyleKind},
    controlbar::ControlBar,
    fps::FpsCounter,
    input::{Input, Validation},
    key_legend::KeyLegend,
    logo::Logo,
    modal::Modal,
    navbar::Navbar,
    screens::{
        answering_leaderboard_screen::AnsweringLeaderboardScreen,
        error_screen::ErrorScreen,
        generic_single_input_screen::{FormValidation, GenericSingleInputScreen},
        home::Home,
        host::HostScreen,
        host_lobby::HostLobby,
        join::JoinScreen,
        join_lobby::JoinLobby,
        podium_screen::PodiumScreen,
        question_configure::QuestionConfigure,
        question_set_edit::QuestionSetEdit,
        question_set_overview::QuestionSetOverview,
    },
    Component,
};
use color_eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{prelude::*, widgets::*};
use tokio::sync::mpsc::UnboundedSender;

pub struct Main {
    mode: Rc<RefCell<Mode>>,
    navbar: Box<dyn Component>,
    main_content: Box<dyn Component>,
    controlbar: Box<dyn Component>,
    action_tx: UnboundedSender<Action>,
    alert: Option<(String, Option<AlertKind>)>,
}

impl Main {
    pub fn new(mode: Mode, action_tx: UnboundedSender<Action>) -> Self {
        let mode_rc = Rc::new(RefCell::new(mode));
        let controlbar = Box::new(ControlBar::new(Rc::clone(&mode_rc)));

        Self {
            mode: mode_rc,
            navbar: Box::new(Navbar::new(Logo::new(), FpsCounter::default())),
            main_content: Box::new(Home::default()),
            controlbar,
            action_tx,
            alert: None,
        }
    }
}

impl Component for Main {
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let root_block = Block::new()
            .borders(Borders::LEFT | Borders::RIGHT)
            .border_style(Style::new().fg(WHITE))
            .border_type(BorderType::QuadrantOutside);
        let [navbar_layout, main_content_layout, controlbar_layout] = Layout::vertical(vec![
            Constraint::Length(2), // Navbar
            Constraint::Fill(1),   // Main content
            Constraint::Length(1), // Controlbar
        ])
        .areas(area);
        frame.render_widget(root_block, main_content_layout);

        let [main_content_layout] = Layout::horizontal(vec![Constraint::Fill(1)])
            .horizontal_margin(1)
            .areas(main_content_layout);

        self.navbar.draw(frame, navbar_layout)?;
        self.main_content.draw(frame, main_content_layout)?;
        self.controlbar.draw(frame, controlbar_layout)?;

        match &self.alert {
            Some((msg, None)) => Modal::new(
                msg.clone(),
                None,
                None,
                KeyLegend::new(vec![("Enter".to_string(), "close".to_string())]),
            )
            .draw(frame, area)?,
            Some((msg, Some(kind))) => {
                let (title_emoji, body, color) = match kind {
                    AlertKind::Success => ("✔ ", Paragraph::new(msg.clone()), LIGHT_GREEN),
                    AlertKind::Info => ("ℹ", Paragraph::new(msg.clone()), DARK_BLUE),
                    AlertKind::Warning => ("⚠ ", Paragraph::new(msg.clone()), YELLOW),
                    AlertKind::Error => ("⛌ ", Paragraph::new(msg.clone()), RED),
                };

                let width = max(
                    msg.split(' ')
                        .map(|word| word.chars().count())
                        .max()
                        .unwrap_or_default(),
                    30,
                );

                Modal::new_styled(
                    format!(" {title_emoji} "),
                    color,
                    Some(body.wrap(Wrap { trim: true }).fg(color).centered()),
                    msg.calc_line_count(width as u16) + 4,
                    KeyLegend::new(vec![("Enter".to_string(), "close".to_string())]),
                    width as u16 + 2,
                )
                .draw(frame, area)?;
            }
            None => (),
        }

        Ok(())
    }

    fn update(&mut self, action: crate::action::Action) -> Result<Option<crate::action::Action>> {
        Ok(match action {
            Action::ChangeMode(mode, mode_data) => {
                *self.mode.borrow_mut() = mode;
                let new_main_content: Option<Box<dyn Component>> = match (mode, mode_data) {
                    (Mode::Home, _) => Some(Box::new(Home::default())),
                    (Mode::QuestionSetCreate, _) => {
                        Some(Box::new(GenericSingleInputScreen::with_validation(
                            "Create new question set",
                            "📃 Title of the new question set",
                            Some(Input::with_validation(
                                "".to_string(),
                                None,
                                Validation::Active(Box::new(|input| {
                                    if input.char_count() > TITLE_LENGTH_LIMIT {
                                        return Err(format!(
                                            "MAX text length is {} ({})",
                                            TITLE_LENGTH_LIMIT,
                                            input.char_count()
                                        ));
                                    }
                                    input
                                        .does_not_match(TITLE_AND_USERNAME_AND_QUESTION_PATTERN)
                                        .map_or(Ok(input), |c| {
                                            Err(format!("Invalid character: {}", c))
                                        })
                                })),
                            )),
                            Button::new(
                                "▶ Continue".to_string(),
                                Box::new(|_| Ok(Some(Action::FormSubmit))),
                                ButtonStyleKind::Filled,
                                WHITE,
                                None,
                            ),
                            Box::new(|form| {
                                let new_name = form.get_value(0);
                                match new_name {
                                    Some(new_name_some) => Ok(Some(Action::ChangeMode(
                                        Mode::QuestionConfigure,
                                        ModeData::QuestionConfigureData(QuestionConfigureStruct {
                                            question_list: QuestionList {
                                                title: new_name_some,
                                                questions: vec![],
                                            },
                                            curr_question_index: 0,
                                            ..Default::default()
                                        }),
                                    ))),
                                    None => Ok(None),
                                }
                            }),
                            FormValidation::OnSubmit(Box::new(|input| {
                                if input.is_blank() {
                                    return Err("Title must be filled in!".to_string());
                                }
                                Ok(())
                            })),
                        )))
                    }
                    (Mode::QuestionSetEdit, _) => Some(Box::new(QuestionSetEdit::new(None))),
                    (_, ModeData::QuestionConfigureData(data)) => {
                        Some(Box::new(QuestionConfigure::new(data)))
                    }
                    (Mode::Join, ModeData::JoinScreenData(data)) => {
                        Some(Box::new(JoinScreen::new(data)))
                    }
                    (Mode::Host, _) => Some(Box::new(HostScreen::default())),
                    (Mode::HostLobby, ModeData::HostLobbyData(data)) => {
                        Some(Box::new(HostLobby::new(data, self.action_tx.clone())))
                    }
                    (Mode::JoinLobby, ModeData::JoinLobbyData(data)) => {
                        Some(Box::new(JoinLobby::new(data, self.action_tx.clone())))
                    }
                    (_, ModeData::QuestionSetOverview(data)) => {
                        Some(Box::new(QuestionSetOverview::new(data)))
                    }
                    (Mode::Error, ModeData::ErrorScreenData(data)) => {
                        Some(Box::new(ErrorScreen::new(data)))
                    }
                    (Mode::Podium, ModeData::Podium(data)) => {
                        Some(Box::new(PodiumScreen::new(data, self.action_tx.clone())))
                    }
                    (Mode::FinalLeaderboard, ModeData::FinalLeaderboard(data)) => {
                        Some(Box::new(AnsweringLeaderboardScreen::new(data)))
                    }
                    _ => None,
                };
                if let Some(new_main_content_some) = new_main_content {
                    self.main_content = new_main_content_some
                }
                None
            }
            Action::Alert(msg, kind) => {
                self.alert = Some((msg, Some(kind)));
                Some(Action::Handled)
            }
            action => {
                for component in [
                    &mut self.main_content,
                    &mut self.navbar,
                    &mut self.controlbar,
                ]
                .iter_mut()
                {
                    if let Some(action) = component.update(action.clone())? {
                        return Ok(Some(action));
                    }
                }
                None
            }
        })
    }

    fn handle_events(&mut self, event: Option<Event>) -> Result<Option<Action>> {
        if self.alert.is_some() {
            if let Some(Event::Key(KeyEvent {
                code: KeyCode::Enter,
                ..
            })) = event
            {
                self.alert = None;
            }
            return Ok(Some(Action::Handled));
        }
        for component in [
            &mut self.main_content,
            &mut self.navbar,
            &mut self.controlbar,
        ]
        .iter_mut()
        {
            if let Some(action) = component.handle_events(event.clone())? {
                return Ok(Some(action));
            }
        }
        Ok(None)
    }

    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        for component in [
            &mut self.main_content,
            &mut self.navbar,
            &mut self.controlbar,
        ]
        .iter_mut()
        {
            if let Some(action) = component.handle_key_event(key)? {
                return Ok(Some(action));
            }
        }
        Ok(None)
    }

    fn handle_mouse_event(
        &mut self,
        mouse: crossterm::event::MouseEvent,
    ) -> Result<Option<Action>> {
        for component in [
            &mut self.main_content,
            &mut self.navbar,
            &mut self.controlbar,
        ]
        .iter_mut()
        {
            if let Some(action) = component.handle_mouse_event(mouse)? {
                return Ok(Some(action));
            }
        }
        Ok(None)
    }
}

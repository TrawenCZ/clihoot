use color_eyre::eyre::Result;
use local_ip_address::local_ip;
use ratatui::{
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::Stylize,
    widgets::{Paragraph, Wrap},
    Frame,
};

use crate::{
    action::{Action, AlertKind},
    components::input::Input,
    structs::gamecode::Gamecode,
    styles::WHITE,
};

use crate::components::{
    ascii_font_generator::AsciiFontGenerator,
    button::{Button, ButtonStyleKind},
    form::Form,
    Component,
};

const SHARE_TEXT: &str = "ℹ Share this code with your friends so that they can join this game:";

const INFO_TEXT: &str =
    "ℹ You can provide your own IP address to generate the gamecode when not playing locally, otherwise leave it as it is.";

pub struct HostLobbyUserList {
    usernames: Vec<String>,
    // form for a button for host to start the game
    form: Form,
    port: String,
}

impl HostLobbyUserList {
    pub fn new(port: String) -> Self {
        let local_ip_address = local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|_| "0.0.0.0".to_string());

        let form = Form::new_vertical(
            vec![
                Box::new(Input::new("IP address".into(), Some(local_ip_address))),
                Box::new(Button::new(
                    "🚀 Start game".into(),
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
            usernames: Vec::new(),
            form,
            port,
        }
    }
}

impl Component for HostLobbyUserList {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    fn update(&mut self, action: Action) -> Result<Option<Action>> {
        match action {
            Action::UpdatePlayers(usernames) => {
                self.usernames = usernames;
            }
            Action::FormSubmit => {
                if self.usernames.is_empty() {
                    return Ok(Some(Action::Alert(
                        "There are no users in the lobby".into(),
                        AlertKind::Warning,
                    )));
                } else {
                    return Ok(Some(Action::StartGame));
                }
            }
            _ => {}
        }

        Ok(None)
    }

    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let [layout] = Layout::horizontal(vec![Constraint::Percentage(80)])
            .flex(Flex::Center)
            .areas(area);
        let [header_layout, gamecode_layout, ip_input_layout, player_list_layout, start_button_layout] =
            Layout::vertical(vec![
                Constraint::Length(2),
                Constraint::Length(3),
                Constraint::Length(5),
                Constraint::Length(2),
                Constraint::Length(3),
            ])
            .flex(Flex::Center)
            .spacing(1)
            .areas(layout);

        // render header
        let mut header =
            AsciiFontGenerator::tiny("Waiting for players".into(), Alignment::Center, WHITE);
        header.draw(frame, header_layout)?;

        let [gamecode_info_layout, gamecode_layout] =
            Layout::vertical(vec![Constraint::Length(1), Constraint::Length(1)])
                .spacing(1)
                .areas(gamecode_layout);

        // render gamecode info text
        let ip_adress = self.form.get_value(0).unwrap_or_default();
        frame.render_widget(
            Paragraph::new(SHARE_TEXT)
                .alignment(Alignment::Center)
                .dim(),
            gamecode_info_layout,
        );

        // render gamecode
        frame.render_widget(
            Paragraph::new(get_camecode_text(&ip_adress, &self.port))
                .alignment(Alignment::Center)
                .bold(),
            gamecode_layout,
        );

        // render ip address input
        let [ip_input_layout] = Layout::horizontal(vec![Constraint::Percentage(40)])
            .flex(Flex::Center)
            .areas(ip_input_layout);

        let [input_layout, info_text_layout] =
            Layout::vertical(vec![Constraint::Length(3), Constraint::Length(2)])
                .flex(Flex::Center)
                .areas(ip_input_layout);

        // render ip address info test
        frame.render_widget(
            Paragraph::new(INFO_TEXT)
                .wrap(Wrap { trim: true })
                .alignment(Alignment::Center)
                .dim(),
            info_text_layout,
        );

        // render player list
        let [list_layout] = Layout::horizontal(vec![Constraint::Percentage(40)])
            .flex(Flex::Center)
            .areas(player_list_layout);

        let user_list_text = match self.usernames.len() {
            0 => "There is nobody in the lobby yet 😔",
            _ => &self.usernames.join(", "),
        };

        frame.render_widget(
            Paragraph::new(format!("Connected players:\n{}", user_list_text))
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            list_layout,
        );

        // render continue button
        let [button_layout] = Layout::horizontal(vec![Constraint::Percentage(40)])
            .flex(Flex::Center)
            .areas(start_button_layout);
        self.form.draw(frame, vec![input_layout, button_layout])?;

        Ok(())
    }
}

fn get_camecode_text(ip_address: &str, port: &str) -> String {
    Gamecode::encode(ip_address, port)
        .unwrap_or_else(|_| "Enter a valid IP address to generate the gamecode".to_string())
}

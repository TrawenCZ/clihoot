use std::{cmp::max, iter::repeat_n, vec};

use color_eyre::Result;
use ratatui::{
    layout::Flex,
    prelude::*,
    widgets::{Block, Padding, Row, Table},
};
use serde::{Deserialize, Serialize};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        button::{Button, ButtonStyleKind},
        form::Form,
        Component,
    },
    structs::players::Leaderboard,
    styles::{BRONZE, DARK_GRAY, GOLD, LIGHT_BLUE, SILVER, WHITE},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnsweringLeaderboardScreenData {
    pub position: u16,
    pub leaderboard: Leaderboard,
    pub is_host: bool,
    pub is_after_game: bool,
}

pub struct AnsweringLeaderboardScreen {
    position: u16,
    leaderboard: Leaderboard,
    is_host: bool,
    form: Form,
}

impl AnsweringLeaderboardScreen {
    pub fn new(
        AnsweringLeaderboardScreenData {
            position,
            leaderboard,
            is_host,
            is_after_game,
        }: AnsweringLeaderboardScreenData,
    ) -> Self {
        Self {
            position,
            leaderboard: leaderboard.into_iter().take(5).collect(),
            is_host,
            form: Form::new(
                vec![Box::new(Button::new(
                    "▶ Continue".to_string(),
                    Box::new(move |_| {
                        if is_after_game {
                            Ok(Some(Action::ChangeMode(Mode::Home, ModeData::NoData)))
                        } else {
                            Ok(Some(Action::NextQuestion))
                        }
                    }),
                    ButtonStyleKind::Filled,
                    WHITE,
                    None,
                ))],
                None,
                is_host,
            ),
        }
    }
}

impl Component for AnsweringLeaderboardScreen {
    fn handle_key_event(
        &mut self,
        key: crossterm::event::KeyEvent,
    ) -> Result<Option<crate::action::Action>> {
        match self.is_host {
            true => self.form.handle_key_event(key),
            false => Ok(None),
        }
    }
    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let rows: Vec<Row> = self
            .leaderboard
            .iter()
            .map(|row| {
                (
                    row.username.clone(),
                    row.points.to_string(),
                    format!("+{}", row.last_question_points),
                )
            })
            // add empty rows if there are less than 5 players
            .chain(repeat_n(
                ("-".into(), "-".into(), "-".into()),
                max(0, 5 - self.leaderboard.len()),
            ))
            .zip([
                Style::new().bg(GOLD),
                Style::new().bg(SILVER),
                Style::new().bg(BRONZE),
                Style::new(),
                Style::new(),
            ])
            .enumerate()
            .flat_map(|(index, ((username, points, last_points), style))| {
                [
                    Row::new(["", "|", "", "|", "", "|", ""]).fg(DARK_GRAY),
                    Row::new([
                        format!(" {}", index + 1),
                        "|".to_string(),
                        username,
                        "|".to_string(),
                        points,
                        "|".to_string(),
                        last_points,
                    ])
                    .style(style)
                    .fg(DARK_GRAY)
                    .bold(),
                ]
            })
            .collect();

        let [leaderboard_text_layout, table_layout, position_layout] = Layout::vertical(vec![
            Constraint::Length(TINY_FONT_HEIGHT as u16),
            // only first 5 people are displayed
            Constraint::Length(13),
            Constraint::Length(TINY_FONT_HEIGHT as u16),
        ])
        .flex(Flex::SpaceAround)
        .areas(area);

        let [table_layout_horizontal] = Layout::horizontal(vec![Constraint::Length(85)])
            .flex(Flex::Center)
            .areas(table_layout);

        let widths = [
            Constraint::Length(8),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(7),
            Constraint::Length(1),
            Constraint::Length(13),
        ];

        let table = Table::new(rows, widths)
            .column_spacing(1)
            .style(Style::default().fg(LIGHT_BLUE))
            .header(
                Row::new(vec![
                    "Position",
                    "|",
                    "Player name",
                    "|",
                    "Score",
                    "|",
                    "Last points",
                ])
                .style(Style::new().bold()),
            )
            .block(
                Block::bordered()
                    .border_set(symbols::border::DOUBLE)
                    .padding(Padding::horizontal(1)),
            )
            .flex(Flex::Center);

        let [continue_button_layout] = Layout::vertical(vec![Constraint::Length(3)])
            .flex(Flex::End)
            .vertical_margin(1)
            .areas(area);
        let [continue_button_layout] = Layout::horizontal(vec![Constraint::Length(20)])
            .flex(Flex::End)
            .horizontal_margin(2)
            .areas(continue_button_layout);

        let mut leaderboard_text =
            AsciiFontGenerator::tiny("Leaderboard".to_string(), Alignment::Center, LIGHT_BLUE);

        if !self.is_host {
            AsciiFontGenerator::tiny(
                format!("You are on position {}", self.position),
                Alignment::Center,
                LIGHT_BLUE,
            )
            .draw(frame, position_layout)?;
        }

        leaderboard_text.draw(frame, leaderboard_text_layout);
        frame.render_widget(table, table_layout_horizontal);

        if self.is_host {
            self.form.draw(frame, vec![continue_button_layout])?;
        }

        Ok(())
    }
}

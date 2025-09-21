use std::{
    cmp::{max, min},
    iter::repeat_n,
    time::{Duration, Instant},
    vec,
};

use color_eyre::Result;
use ratatui::{layout::Flex, prelude::*};
use serde::{Deserialize, Serialize};
use tokio::{sync::mpsc::UnboundedSender, task};

use crate::{
    action::Action,
    app::{Mode, ModeData},
    components::{
        ascii_font_generator::{AsciiFontGenerator, TINY_FONT_HEIGHT},
        Component,
    },
    structs::players::Leaderboard,
    styles::{BRONZE, GOLD, LIGHT_BLUE, SILVER},
    utils::{string_utils::StringSliceWrapper, timer::Timer},
};

use super::answering_leaderboard_screen::AnsweringLeaderboardScreenData;

const PLACE_STATE_DURATION: u64 = 7;
const FULL_ANIMATION_DURATION: u64 = PLACE_STATE_DURATION * 3; // does not count the wait time before showing the leaderboard
const WAIT_FOR_LEADERBOARD: u64 = 5;
const TYPE_SPEED: u64 = 100; // ms per character

enum PlaceRenderState {
    NoRender,
    ShouldRenderThird,
    ShouldRenderSecond,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PodiumScreenData {
    pub position: u16,
    pub leaderboard: Leaderboard,
    pub is_host: bool,
}

pub struct PodiumScreen {
    position: u16,
    leaderboard: Leaderboard,
    timer: Timer,
    is_host: bool,
    clock: Instant,
    typing_progress: usize,
}

impl PodiumScreen {
    pub fn new(
        PodiumScreenData {
            position,
            mut leaderboard,
            is_host,
        }: PodiumScreenData,
        action_tx: UnboundedSender<Action>,
    ) -> Self {
        leaderboard.sort_by(|a, b| b.points.cmp(&a.points));
        {
            let leaderboard = leaderboard.clone();
            task::spawn(async move {
                tokio::time::sleep(Duration::new(
                    FULL_ANIMATION_DURATION + WAIT_FOR_LEADERBOARD,
                    0,
                ))
                .await;
                action_tx
                    .send(Action::ChangeMode(
                        Mode::FinalLeaderboard,
                        ModeData::FinalLeaderboard(AnsweringLeaderboardScreenData {
                            is_after_game: true,
                            leaderboard,
                            position,
                            is_host: true,
                        }),
                    ))
                    .ok();
            });
        }

        Self {
            timer: Timer::new(Duration::new(FULL_ANIMATION_DURATION, 0)),
            position,
            leaderboard: leaderboard.into_iter().take(3).collect(),
            is_host,
            clock: Instant::now(),
            typing_progress: 0,
        }
    }
}

impl Component for PodiumScreen {
    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        self.timer.tick(1000);

        let default_noone = String::from("-");
        let podium: Vec<&String> = self
            .leaderboard
            .iter()
            .map(|row| &row.username)
            .chain(repeat_n(&default_noone, max(0, 3 - self.leaderboard.len())))
            .collect();

        let [first, second, third] = [podium[0].clone(), podium[1].clone(), podium[2].clone()];

        let [phrase_layout, podium_layout, second_and_third_places_layout, position_layout] =
            Layout::vertical(vec![
                Constraint::Length(TINY_FONT_HEIGHT as u16),
                Constraint::Length(8),
                Constraint::Length(TINY_FONT_HEIGHT as u16),
                Constraint::Length(TINY_FONT_HEIGHT as u16),
            ])
            .flex(Flex::SpaceAround)
            .areas(area);

        let [podium_player_name_layout, podium_text_layout, podium_position_layout] =
            Layout::vertical(vec![
                Constraint::Length(TINY_FONT_HEIGHT as u16),
                Constraint::Length(TINY_FONT_HEIGHT as u16),
                Constraint::Length(TINY_FONT_HEIGHT as u16),
            ])
            .flex(Flex::Center)
            .spacing(1)
            .areas(podium_layout);

        let [second_place_layout, third_place_layout] =
            Layout::horizontal(vec![Constraint::Fill(1), Constraint::Fill(1)])
                .flex(Flex::Center)
                .spacing(3)
                .areas(second_and_third_places_layout);

        let (name, color, position, position_stringified, places_render_state) =
        // 0..=PLACE_STATE_DURATION - 1 => first
        // PLACE_STATE_DURATION..=2 * PLACE_STATE_DURATION - 1 => second
        // _ => third
            match self.timer.remaining().as_secs() {
                0..=6 => (
                    first.clone(),
                    GOLD,
                    1,
                    "And the winner is...",
                    PlaceRenderState::ShouldRenderSecond,
                ),
                7..=13 => (
                    second.clone(),
                    SILVER,
                    2,
                    "The second place goes to...",
                    PlaceRenderState::ShouldRenderThird,
                ),
                _ => (
                    third.clone(),
                    BRONZE,
                    3,
                    "The third place belongs to...",
                    PlaceRenderState::NoRender,
                ),
            };

        let current_time_in_seconds = self.timer.remaining().as_secs();
        if current_time_in_seconds % PLACE_STATE_DURATION < (PLACE_STATE_DURATION / 2)
            && current_time_in_seconds != FULL_ANIMATION_DURATION
        {
            self.typing_progress = 0;
            AsciiFontGenerator::tiny(name.clone(), Alignment::Center, color)
                .draw(frame, podium_player_name_layout);
        } else {
            let elapsed_time = self.clock.elapsed();
            if elapsed_time >= Duration::from_millis(TYPE_SPEED) {
                self.clock = Instant::now();
                self.typing_progress =
                    min(self.typing_progress + 1, position_stringified.char_count());
            }

            let typing_position_stringified =
                position_stringified[..self.typing_progress].to_string();
            AsciiFontGenerator::tiny(typing_position_stringified, Alignment::Center, color)
                .draw(frame, phrase_layout);
        }

        AsciiFontGenerator::tiny(
            "___----------------------------___".to_string(),
            Alignment::Center,
            color,
        )
        .draw(frame, podium_text_layout);

        AsciiFontGenerator::tiny(position.to_string(), Alignment::Center, color)
            .draw(frame, podium_position_layout);

        match places_render_state {
            PlaceRenderState::ShouldRenderSecond => {
                AsciiFontGenerator::tiny(format!("2. {}", second), Alignment::Right, SILVER)
                    .draw(frame, second_place_layout);
                AsciiFontGenerator::tiny(format!("3. {}", third), Alignment::Left, BRONZE)
                    .draw(frame, third_place_layout);
            }
            PlaceRenderState::ShouldRenderThird => {
                AsciiFontGenerator::tiny(format!("3. {}", third), Alignment::Left, BRONZE)
                    .draw(frame, third_place_layout);
            }
            _ => (),
        }

        if self.timer.is_done() {
            AsciiFontGenerator::tiny("Congratz!".to_string(), Alignment::Center, color)
                .draw(frame, phrase_layout);

            if !self.is_host {
                AsciiFontGenerator::tiny(
                    format!("You ended up in position {}", self.position),
                    Alignment::Center,
                    LIGHT_BLUE,
                )
                .draw(frame, position_layout)?;
            }
        }

        Ok(())
    }
}

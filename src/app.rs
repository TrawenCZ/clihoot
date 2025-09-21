#[cfg(feature = "audio")]
use std::{fs::File, io::BufReader};

use color_eyre::Result;
use crossterm::event::KeyEvent;
use ratatui::prelude::Rect;
#[cfg(feature = "audio")]
use rodio::{Decoder, OutputStream, Source};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tracing::{debug, info};

use crate::{
    action::Action,
    components::{
        main::Main,
        screens::{
            answering_leaderboard_screen::AnsweringLeaderboardScreenData,
            error_screen::ErrorScreenData, host_lobby::HostLobbyData, join::JoinScreenData,
            join_lobby::JoinLobbyData, podium_screen::PodiumScreenData,
            question_set_overview::QuestionSetOverviewData,
        },
        Component,
    },
    config::Config,
    structs::mode_data::QuestionConfigureStruct,
    tui::{Event, Tui},
};

pub struct App {
    config: Config,
    tick_rate: f64,
    frame_rate: f64,
    main_component: Box<dyn Component>,
    should_quit: bool,
    should_suspend: bool,
    mode: Mode,
    mode_data: ModeData,
    last_tick_key_events: Vec<KeyEvent>,
    action_tx: mpsc::UnboundedSender<Action>,
    action_rx: mpsc::UnboundedReceiver<Action>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ModeData {
    #[default]
    NoData,
    ErrorScreenData(ErrorScreenData),
    QuestionConfigureData(QuestionConfigureStruct),
    QuestionSetOverview(QuestionSetOverviewData),
    HostLobbyData(HostLobbyData),
    JoinLobbyData(JoinLobbyData),
    JoinScreenData(JoinScreenData),
    AnsweringLeaderboard(AnsweringLeaderboardScreenData),
    Podium(PodiumScreenData),
    FinalLeaderboard(AnsweringLeaderboardScreenData),
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Home,
    Join,
    AnsweringQuizQuestion,
    AnsweringTrueFalseQuestion,
    AnsweringQuizQuestionEvaluation,
    AnsweringTrueFalseQuestionEvaluation,
    AnsweringWait,
    AnsweringLeaderboard,
    Countdown,
    Error,
    Host,
    HostLobby,
    JoinLobby,
    QuestionSetCreate,
    QuestionSetEdit,
    QuestionConfigure,
    QuestionSetOverview,
    Podium,
    FinalLeaderboard,
}

impl App {
    pub fn new(tick_rate: f64, frame_rate: f64) -> Result<Self> {
        let (action_tx, action_rx) = mpsc::unbounded_channel();
        Ok(Self {
            tick_rate,
            frame_rate,
            main_component: Box::new(Main::new(Mode::default(), action_tx.clone())),
            should_quit: false,
            should_suspend: false,
            config: Config::new()?,
            mode: Mode::default(),
            mode_data: ModeData::default(),
            last_tick_key_events: Vec::new(),
            action_tx,
            action_rx,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        #[cfg(feature = "audio")]
        let (_stream, stream_handle) = OutputStream::try_default().unwrap();
        #[cfg(feature = "audio")]
        // Load a sound from a file, using a path relative to Cargo.toml
        let file = BufReader::new(File::open("assets/clihoot-soundtrack.mp3").unwrap());
        #[cfg(feature = "audio")]
        // Decode that sound file into a source
        let source = Decoder::new_looped(file).unwrap();
        #[cfg(feature = "audio")]
        // Play the sound directly on the device
        let _ = stream_handle.play_raw(source.convert_samples());

        let mut tui = Tui::new()?
            // .mouse(true) // uncomment this line to enable mouse support
            .tick_rate(self.tick_rate)
            .frame_rate(self.frame_rate);
        tui.enter()?;

        self.main_component
            .register_action_handler(self.action_tx.clone())?;

        self.main_component
            .register_config_handler(self.config.clone())?;

        self.main_component.init(tui.size()?)?;

        let action_tx = self.action_tx.clone();
        loop {
            self.handle_events(&mut tui).await?;
            self.handle_actions(&mut tui)?;
            if self.should_suspend {
                tui.suspend()?;
                action_tx.send(Action::Resume)?;
                action_tx.send(Action::ClearScreen)?;
                // tui.mouse(true);
                tui.enter()?;
            } else if self.should_quit {
                tui.stop()?;
                break;
            }
        }
        tui.exit()?;
        Ok(())
    }

    async fn handle_events(&mut self, tui: &mut Tui) -> Result<()> {
        let Some(event) = tui.next_event().await else {
            return Ok(());
        };
        let action_tx = self.action_tx.clone();
        match event {
            Event::Quit => action_tx.send(Action::Quit)?,
            Event::Tick => action_tx.send(Action::Tick)?,
            Event::Render => action_tx.send(Action::Render)?,
            Event::Resize(x, y) => action_tx.send(Action::Resize(x, y))?,
            Event::Key(key) => self.handle_key_event(key)?,
            _ => {}
        }

        if let Some(action) = self.main_component.handle_events(Some(event.clone()))? {
            action_tx.send(action)?;
        }

        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        let action_tx = self.action_tx.clone();
        let Some(keymap) = self.config.keybindings.get(&self.mode) else {
            return Ok(());
        };
        match keymap.get(&vec![key]) {
            Some(action) => {
                info!("Got action: {action:?}");
                action_tx.send(action.clone())?;
            }
            _ => {
                // If the key was not handled as a single key action,
                // then consider it for multi-key combinations.
                self.last_tick_key_events.push(key);

                // Check for multi-key combinations
                if let Some(action) = keymap.get(&self.last_tick_key_events) {
                    info!("Got action: {action:?}");
                    action_tx.send(action.clone())?;
                }
            }
        }
        Ok(())
    }

    fn handle_actions(&mut self, tui: &mut Tui) -> Result<()> {
        while let Ok(action) = self.action_rx.try_recv() {
            if action != Action::Tick && action != Action::Render {
                debug!("{action:?}");
            }
            match action.clone() {
                Action::Tick => {
                    self.last_tick_key_events.drain(..);
                }
                Action::Quit => self.should_quit = true,
                Action::Suspend => self.should_suspend = true,
                Action::Resume => self.should_suspend = false,
                Action::ClearScreen => tui.terminal.clear()?,
                Action::Resize(w, h) => self.handle_resize(tui, w, h)?,
                Action::Render => self.render(tui)?,
                Action::ChangeMode(mode, mode_data) => {
                    self.mode = mode;
                    self.mode_data = mode_data;
                }
                _ => {}
            }
            if let Some(action) = self.main_component.update(action.clone())? {
                self.action_tx.send(action)?
            };
        }
        Ok(())
    }

    fn handle_resize(&mut self, tui: &mut Tui, w: u16, h: u16) -> Result<()> {
        tui.resize(Rect::new(0, 0, w, h))?;
        self.render(tui)?;
        Ok(())
    }

    fn render(&mut self, tui: &mut Tui) -> Result<()> {
        tui.draw(|frame| {
            if let Err(err) = self.main_component.draw(frame, frame.area()) {
                let _ = self
                    .action_tx
                    .send(Action::Error(format!("Failed to draw: {:?}", err)));
            }
        })?;
        Ok(())
    }
}

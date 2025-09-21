use std::net::SocketAddr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderboardRow {
    pub username: String,
    pub points: u16,
    pub last_question_points: u16,
}

pub type Leaderboard = Vec<LeaderboardRow>;

// structs to handle players in the host lobby

#[allow(dead_code)]
pub struct Player {
    addr: SocketAddr,
    username: String,
    points: u16,
    last_question_points: u16,
}

pub struct Players {
    players: Vec<Player>,
}

#[allow(dead_code)]
impl Player {
    pub fn new(addr: SocketAddr, username: String) -> Self {
        Self {
            addr,
            username,
            points: 0,
            last_question_points: 0,
        }
    }

    pub fn get_leaderboard_data(&self) -> LeaderboardRow {
        LeaderboardRow {
            username: self.username.clone(),
            points: self.points,
            last_question_points: self.last_question_points,
        }
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn add_points(&mut self, points: u16) {
        self.last_question_points = points;
        self.points += points;
    }

    pub fn reset_last_points(&mut self) {
        self.last_question_points = 0;
    }
}

#[allow(dead_code)]
impl Players {
    pub fn new() -> Self {
        Self {
            players: Vec::new(),
        }
    }

    pub fn get_leaderboard_data(&self) -> Leaderboard {
        let mut leaderboard: Leaderboard = self
            .players
            .iter()
            .map(|player| player.get_leaderboard_data())
            .collect();
        // sort by most points to least points
        leaderboard.sort_by(|a, b| b.points.cmp(&a.points));
        leaderboard
    }

    pub fn add_player(&mut self, addr: SocketAddr, username: String) {
        self.players.push(Player::new(addr, username));
    }

    pub fn add_points(&mut self, addr: &SocketAddr, points: u16) {
        if let Some(player) = self.players.iter_mut().find(|player| &player.addr == addr) {
            player.add_points(points);
        }
    }

    pub fn remove_player(&mut self, addr: &SocketAddr) {
        self.players.retain(|player| &player.addr != addr);
    }

    pub fn get_players(&self) -> Vec<&Player> {
        self.players.iter().collect()
    }

    pub fn is_username_available(&self, username: &str) -> bool {
        !self.players.iter().any(|user| username == user.username)
    }

    pub fn usernames(&self) -> Vec<String> {
        self.players
            .iter()
            .map(|user| user.username.clone())
            .collect()
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn reset_last_points(&mut self) {
        for player in self.players.iter_mut() {
            player.reset_last_points();
        }
    }
}

impl Default for Players {
    fn default() -> Self {
        Self::new()
    }
}

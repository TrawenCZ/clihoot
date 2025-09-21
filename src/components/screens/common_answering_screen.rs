use color_eyre::Result;
use ratatui::{
    layout::Rect,
    style::Stylize,
    widgets::{Block, Padding, Paragraph},
    Frame,
};

use crate::{
    components::{multiline_tiny_ascii_text::MultiLineTinyAsciiText, Component},
    styles::{LIGHT_BLUE, RED, WHITE},
    utils::{question_constants::QUESTION_MAX_LINES, timer::Timer},
};

pub fn timer_component(timer: &Timer) -> Paragraph {
    let timer_string = timer.formatted_time();
    let (timer_text, timer_color) = match timer.remaining().as_secs() {
        4..=10 => (format!("🚨🚨  {timer_string} 🚨🚨"), RED),
        1..=3 => (format!("🆘🆘  {timer_string} 🆘🆘"), RED),
        0 => (String::from("💥💥💥  Time is up! 💥💥💥"), RED),
        _ => (format!("{timer_string}⌛"), LIGHT_BLUE),
    };

    Paragraph::new(timer_text)
        .centered()
        .fg(timer_color)
        .block(Block::new().bg(WHITE).padding(Padding::vertical(1)))
        .bold()
}

pub fn render_question(frame: &mut Frame, question_layout: Rect, question: &str) -> Result<()> {
    MultiLineTinyAsciiText::new(question.to_string(), QUESTION_MAX_LINES as usize)
        .draw(frame, question_layout)
}

use color_eyre::Result;
use ratatui::{prelude::*, widgets::Block};

use crate::{
    action::Action,
    components::{
        button::{Button, ButtonStyleKind},
        form::Form,
        input::Input,
        Component,
    },
    styles::WHITE,
};

pub struct FormUsageExample {
    form: Form,
}

impl Default for FormUsageExample {
    fn default() -> Self {
        // You should be able to do Form in Form, as Form itself implements Focus trait too
        let form = Form::new(
            vec![
                Box::new(Input::new("First Input".to_string(), None)),
                Box::new(Input::new("Second Input".to_string(), None)),
                Box::new(Button::new(
                    "Click to Quit".to_string(),
                    Box::new(|_| Ok(Some(Action::Quit))),
                    ButtonStyleKind::Filled,
                    WHITE,
                    None,
                )),
                Box::new(Button::new(
                    "Click to record key".to_string(),
                    Box::new(|key| {
                        println!("Pressed: '{}'", key.code);
                        Ok(Some(Action::Handled))
                    }),
                    ButtonStyleKind::Outlined,
                    WHITE,
                    None,
                )),
            ],
            None,
            true,
        );
        Self { form }
    }
}

impl Component for FormUsageExample {
    fn handle_key_event(&mut self, key: crossterm::event::KeyEvent) -> Result<Option<Action>> {
        self.form.handle_key_event(key)
    }

    #[allow(unused)]
    fn draw(&mut self, frame: &mut Frame, area: Rect) -> Result<()> {
        let block = Block::bordered().title(" Form Example ");
        let [vertical_layout_limit] = Layout::vertical(vec![Constraint::Length(5)]).areas(area);
        let layout_for_inputs = Layout::horizontal(vec![
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ]) // This vector size MUST BE THE SAME or GREATER than the length of Focusables vector
        .split(block.inner(vertical_layout_limit));
        frame.render_widget(block, area);
        self.form.draw(frame, layout_for_inputs.to_vec());
        Ok(())
    }
}

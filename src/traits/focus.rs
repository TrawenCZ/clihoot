pub trait Focus {
    fn focus(&mut self) -> &mut dyn Focus;

    fn blur(&mut self) -> &mut dyn Focus;

    #[allow(unused)]
    fn is_focused(&self) -> bool;
}

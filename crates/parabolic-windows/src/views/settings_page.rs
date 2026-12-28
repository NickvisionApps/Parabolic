use windows_reactor::{Component, ComponentContext, Grid, View, ViewContext};

#[derive(Debug)]
pub enum SettingsPageMessage {
    Ignore,
}

#[derive(Debug)]
pub struct SettingsPage;

impl Component for SettingsPage {
    type Input = ();
    type Message = SettingsPageMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {}
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            SettingsPageMessage::Ignore => {}
        }
    }

    fn view(&self, _input: &Self::Input, _context: &mut ViewContext<Self>) -> View {
        Grid::new().into()
    }
}

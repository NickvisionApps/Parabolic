use windows_reactor::{Component, ComponentContext, Grid, View, ViewContext};

#[derive(Debug)]
pub enum HomePageMessage {
    Ignore,
}

#[derive(Debug)]
pub struct HomePage;

impl Component for HomePage {
    type Input = ();
    type Message = HomePageMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {}
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            HomePageMessage::Ignore => {}
        }
    }

    fn view(&self, _input: &Self::Input, _context: &mut ViewContext<Self>) -> View {
        Grid::new().into()
    }
}

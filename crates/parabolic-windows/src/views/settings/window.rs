use crate::{
    controls::{
        error::ErrorDialog,
        settings::{SettingsCard, SettingsLayout},
    },
    helpers::traits::ComboBoxExt,
    views::settings::SettingsPageInput,
};
use parabolic_core::{config, translation};
use windows_reactor::{
    ComboBox, Component, ComponentContext, ContentDialogExt, HorizontalAlignment, View, ViewContext,
};

#[derive(Debug)]
pub enum WindowViewMessage {
    DialogClosed,
    ThemeSelected(Option<usize>),
}

#[derive(Debug)]
pub struct WindowView {
    error: Option<String>,
}

impl WindowView {
    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_theme_selected(&mut self, index: Option<usize>, context: &ComponentContext<Self>) {
        if let Some(theme) = ComboBox::selected_variant(index) {
            match config::window_options().and_then(|mut options| {
                options.set_theme(theme);
                config::set_window_options(options)
            }) {
                Ok(()) => context.input().theme_changed().call(()),
                Err(error) => self.error = Some(error.to_string()),
            }
        }
    }
}

impl Component for WindowView {
    type Input = SettingsPageInput;
    type Message = WindowViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::window_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            WindowViewMessage::DialogClosed => self.on_dialog_closed(),
            WindowViewMessage::ThemeSelected(index) => self.on_theme_selected(index, context),
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Window"))
                .cards([View::from(
                    SettingsCard::new()
                        .header(translation::_g("Theme"))
                        .content_alignment(input.alignment())
                        .content(
                            ComboBox::new()
                                .automation_name(translation::_g("Theme"))
                                .width(200.0)
                                .horizontal_alignment(HorizontalAlignment::Left)
                                .variants(config::window_options().unwrap_or_default().theme())
                                .on_selection_changed(
                                    context.callback(WindowViewMessage::ThemeSelected),
                                ),
                        ),
                )]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| WindowViewMessage::DialogClosed))
                .into(),
        )
    }
}

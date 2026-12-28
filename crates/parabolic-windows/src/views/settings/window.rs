use crate::{
    controls::{
        error::ErrorDialog,
        settings::{SettingsCard, SettingsLayout},
    },
    views::settings::SettingsPageInput,
};
use parabolic_core::{config, translation, window::Theme};
use std::iter;
use strum::VariantArray;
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
            WindowViewMessage::DialogClosed => self.error = None,
            WindowViewMessage::ThemeSelected(index) => {
                if let Some(theme) = index.and_then(|index| Theme::VARIANTS.get(index)) {
                    match config::window_options().and_then(|mut options| {
                        options.set_theme(*theme);
                        config::set_window_options(options)
                    }) {
                        Ok(()) => context.input().theme_changed().call(()),
                        Err(error) => self.error = Some(error.to_string()),
                    }
                }
            }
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
                                .width(200.0)
                                .horizontal_alignment(HorizontalAlignment::Left)
                                .automation_name(translation::_g("Theme"))
                                .items_source(Theme::VARIANTS.iter().map(ToString::to_string))
                                .selected_index(
                                    Theme::VARIANTS
                                        .iter()
                                        .zip(iter::repeat(
                                            config::window_options().unwrap_or_default().theme(),
                                        ))
                                        .position(|(value, theme)| *value == theme)
                                        .unwrap_or_default(),
                                )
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

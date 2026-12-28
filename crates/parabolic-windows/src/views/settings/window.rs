use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard},
};
use parabolic_core::{config, translation, window::Theme};
use strum::VariantArray;
use windows_reactor::{
    Callback, ComboBox, Component, ComponentContext, ContentDialogExt, FontWeight, Grid,
    GridLength, HorizontalAlignment, ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock,
    TextWrapping, Thickness, View, ViewContext,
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
    type Input = (Callback<()>, ContentAlignment);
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
                        Ok(()) => context.input().0.call(()),
                        Err(error) => self.error = Some(error.to_string()),
                    }
                }
            }
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let alignment = &input.1;
        let options = config::window_options().unwrap_or_default();
        View::from(
            Grid::new()
                .rows([GridLength::Auto, GridLength::STAR])
                .children((
                    StackPanel::new()
                        .grid_row(0)
                        .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                        .max_width(1000.0)
                        .children((TextBlock::new()
                            .text(translation::_g("Window"))
                            .font_size(28.0)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .text_wrapping(TextWrapping::Wrap),)),
                    ScrollViewer::new()
                        .grid_row(1)
                        .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                        .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                        .content(
                            Grid::new().children((StackPanel::new()
                                .spacing(4.0)
                                .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                                .max_width(1000.0)
                                .children((View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Theme"))
                                        .content_alignment(*alignment)
                                        .content(
                                            ComboBox::new()
                                                .width(200.0)
                                                .horizontal_alignment(HorizontalAlignment::Left)
                                                .automation_name(translation::_g("Theme"))
                                                .items_source(
                                                    Theme::VARIANTS.iter().map(ToString::to_string),
                                                )
                                                .selected_index(
                                                    Theme::VARIANTS
                                                        .iter()
                                                        .position(|value| *value == options.theme())
                                                        .unwrap_or_default(),
                                                )
                                                .on_selection_changed(
                                                    context
                                                        .callback(WindowViewMessage::ThemeSelected),
                                                ),
                                        ),
                                ),)),)),
                        ),
                )),
        )
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| WindowViewMessage::DialogClosed),
        ))
    }
}

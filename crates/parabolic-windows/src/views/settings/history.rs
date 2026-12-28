use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard},
};
use parabolic_core::{config, history::Length, translation};
use strum::VariantArray;
use windows_reactor::{
    ComboBox, Component, ComponentContext, ContentDialogExt, FontWeight, Grid, GridLength,
    HorizontalAlignment, ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextWrapping,
    Thickness, View, ViewContext,
};

#[derive(Debug)]
pub enum HistoryViewMessage {
    DialogClosed,
    LengthSelected(Option<usize>),
}

#[derive(Debug)]
pub struct HistoryView {
    error: Option<String>,
}

impl Component for HistoryView {
    type Input = ContentAlignment;
    type Message = HistoryViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::history_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            HistoryViewMessage::DialogClosed => self.error = None,
            HistoryViewMessage::LengthSelected(index) => {
                if let Some(length) = index.and_then(|index| Length::VARIANTS.get(index)) {
                    self.error = config::history_options()
                        .and_then(|mut options| {
                            options.set_length(*length);
                            config::set_history_options(options)
                        })
                        .err()
                        .map(|error| error.to_string());
                }
            }
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::history_options().unwrap_or_default();
        View::from(
            Grid::new()
                .rows([GridLength::Auto, GridLength::STAR])
                .children((
                    StackPanel::new()
                        .grid_row(0)
                        .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                        .max_width(1000.0)
                        .children((TextBlock::new()
                            .text(translation::_g("History"))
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
                                        .header(translation::_g("Download History Length"))
                                        .content_alignment(*alignment)
                                        .content(
                                            ComboBox::new()
                                                .width(200.0)
                                                .horizontal_alignment(HorizontalAlignment::Left)
                                                .automation_name(translation::_g(
                                                    "Download History Length",
                                                ))
                                                .items_source(
                                                    Length::VARIANTS
                                                        .iter()
                                                        .map(ToString::to_string),
                                                )
                                                .selected_index(
                                                    Length::VARIANTS
                                                        .iter()
                                                        .position(|value| {
                                                            *value == options.length()
                                                        })
                                                        .unwrap_or_default(),
                                                )
                                                .on_selection_changed(
                                                    context.callback(
                                                        HistoryViewMessage::LengthSelected,
                                                    ),
                                                ),
                                        ),
                                ),)),)),
                        ),
                )),
        )
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| HistoryViewMessage::DialogClosed),
        ))
    }
}

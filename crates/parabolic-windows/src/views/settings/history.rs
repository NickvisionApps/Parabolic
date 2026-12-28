use crate::controls::{
    error::ErrorDialog,
    settings::{ContentAlignment, SettingsCard, SettingsLayout},
};
use parabolic_core::{config, history::Length, translation};
use std::iter;
use strum::VariantArray;
use windows_reactor::{
    ComboBox, Component, ComponentContext, ContentDialogExt, HorizontalAlignment, View, ViewContext,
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
        View::from(
            SettingsLayout::new()
                .title(translation::_g("History"))
                .cards([View::from(
                    SettingsCard::new()
                        .header(translation::_g("Download History Length"))
                        .content_alignment(*alignment)
                        .content(
                            ComboBox::new()
                                .width(200.0)
                                .horizontal_alignment(HorizontalAlignment::Left)
                                .automation_name(translation::_g("Download History Length"))
                                .items_source(Length::VARIANTS.iter().map(ToString::to_string))
                                .selected_index(
                                    Length::VARIANTS
                                        .iter()
                                        .zip(iter::repeat(
                                            config::history_options().unwrap_or_default().length(),
                                        ))
                                        .position(|(value, length)| *value == length)
                                        .unwrap_or_default(),
                                )
                                .on_selection_changed(
                                    context.callback(HistoryViewMessage::LengthSelected),
                                ),
                        ),
                )]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| HistoryViewMessage::DialogClosed))
                .into(),
        )
    }
}

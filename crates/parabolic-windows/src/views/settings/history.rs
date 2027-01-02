use crate::{
    controls::{
        error::ErrorDialog,
        settings::{ContentAlignment, SettingsCard, SettingsLayout},
    },
    helpers::traits::ComboBoxExt,
};
use parabolic_core::{
    config::{self, Configure},
    history, translation,
};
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
    error: Option<config::Error>,
}

impl HistoryView {
    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_length_selected(&mut self, index: Option<usize>) {
        if let Some(length) = ComboBox::selected_variant(index) {
            self.error = history::Options::configure(|options| options.set_length(length)).err();
        }
    }
}

impl Component for HistoryView {
    type Input = ContentAlignment;
    type Message = HistoryViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: history::Options::load().err(),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            HistoryViewMessage::DialogClosed => self.on_dialog_closed(),
            HistoryViewMessage::LengthSelected(index) => self.on_length_selected(index),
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
                                .automation_name(translation::_g("Download History Length"))
                                .width(200.0)
                                .horizontal_alignment(HorizontalAlignment::Left)
                                .variants(history::Options::load().unwrap_or_default().length())
                                .on_selection_changed(
                                    context.callback(HistoryViewMessage::LengthSelected),
                                ),
                        ),
                )]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.as_ref())
                .on_closed(context.callback(|_| HistoryViewMessage::DialogClosed))
                .into(),
        )
    }
}

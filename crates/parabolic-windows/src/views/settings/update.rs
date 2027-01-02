use crate::{
    controls::{
        error::ErrorDialog,
        settings::{ContentAlignment, SettingsCard, SettingsLayout},
    },
    helpers::traits::ViewExt,
};
use parabolic_core::{
    config::{self, Configure},
    translation, update,
};
use windows_reactor::{Component, ComponentContext, View, ViewContext};

#[derive(Debug)]
pub enum UpdateViewMessage {
    AllowPreviewUpdatesToggled(bool),
    AutomaticallyCheckForUpdatesToggled(bool),
    DialogClosed,
}

#[derive(Debug)]
pub struct UpdateView {
    error: Option<config::Error>,
}

impl UpdateView {
    fn on_allow_preview_updates_toggled(&mut self, value: bool) {
        self.error =
            update::Options::configure(|options| options.set_allow_preview_updates(value)).err();
    }

    fn on_automatically_check_for_updates_toggled(&mut self, value: bool) {
        self.error = update::Options::configure(|options| {
            options.set_automatically_check_for_updates(value);
        })
        .err();
    }

    fn on_dialog_closed(&mut self) {
        self.error = None;
    }
}

impl Component for UpdateView {
    type Input = ContentAlignment;
    type Message = UpdateViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: update::Options::load().err(),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            UpdateViewMessage::AllowPreviewUpdatesToggled(value) => {
                self.on_allow_preview_updates_toggled(value);
            }
            UpdateViewMessage::AutomaticallyCheckForUpdatesToggled(value) => {
                self.on_automatically_check_for_updates_toggled(value);
            }
            UpdateViewMessage::DialogClosed => self.on_dialog_closed(),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = update::Options::load().unwrap_or_default();
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Updates"))
                .cards([
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Automatically Check for Updates"))
                            .content_alignment(*alignment)
                            .toggle(
                                options.automatically_check_for_updates(),
                                context.callback(
                                    UpdateViewMessage::AutomaticallyCheckForUpdatesToggled,
                                ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Allow Preview Updates"))
                            .description(translation::_g(
                                "Include preview versions of the app and its dependencies, such as yt-dlp nightly builds.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.allow_preview_updates(),
                                context.callback(UpdateViewMessage::AllowPreviewUpdatesToggled),
                            ),
                    ),
                ]),
        )
        .error_dialog(
            ErrorDialog::new()
                .error(self.error.as_ref())
                .on_closed(context.callback(|_| UpdateViewMessage::DialogClosed)),
        )
    }
}

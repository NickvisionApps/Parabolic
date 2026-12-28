use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard},
};
use parabolic_core::{config, translation};
use windows_reactor::{
    Component, ComponentContext, ContentDialogExt, FontWeight, Grid, GridLength,
    ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextWrapping, Thickness,
    ToggleSwitch, View, ViewContext,
};

#[derive(Debug)]
pub enum UpdateViewMessage {
    AllowPreviewUpdatesToggled(bool),
    AutomaticallyCheckForUpdatesToggled(bool),
    DialogClosed,
}

#[derive(Debug)]
pub struct UpdateView {
    error: Option<String>,
}

impl Component for UpdateView {
    type Input = ContentAlignment;
    type Message = UpdateViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::update_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        self.error = config::update_options()
            .and_then(|mut options| {
                match message {
                    UpdateViewMessage::AllowPreviewUpdatesToggled(value) => {
                        options.set_allow_preview_updates(value)
                    }
                    UpdateViewMessage::AutomaticallyCheckForUpdatesToggled(value) => {
                        options.set_automatically_check_for_updates(value)
                    }
                    UpdateViewMessage::DialogClosed => return Ok(()),
                }
                config::set_update_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::update_options().unwrap_or_default();
        View::from(Grid::new().rows([GridLength::Auto, GridLength::STAR]).children((
            StackPanel::new().grid_row(0).margin(Thickness::new(24.0, 24.0, 24.0, 16.0)).max_width(1000.0).children((TextBlock::new().text(translation::_g("Updates")).font_size(28.0).font_weight(FontWeight::SEMI_BOLD).text_wrapping(TextWrapping::Wrap),)),
            ScrollViewer::new().grid_row(1).horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled).vertical_scroll_bar_visibility(ScrollBarVisibility::Auto).content(Grid::new().children((StackPanel::new().spacing(4.0).margin(Thickness::new(24.0, 0.0, 24.0, 24.0)).max_width(1000.0).children((View::from(SettingsCard::new().header(translation::_g("Automatically Check for Updates")).content_alignment(*alignment).content(ToggleSwitch::new().min_width(0.0).automation_name(translation::_g("Automatically Check for Updates")).on_content(translation::_g("On")).off_content(translation::_g("Off")).is_on(options.automatically_check_for_updates()).on_toggled(context.callback(UpdateViewMessage::AutomaticallyCheckForUpdatesToggled)))), View::from(SettingsCard::new().header(translation::_g("Allow Preview Updates")).description(translation::_g(
                    "Include preview versions of the app and its dependencies, such as yt-dlp nightly builds.",
                )).content_alignment(*alignment).content(ToggleSwitch::new().min_width(0.0).automation_name(translation::_g("Allow Preview Updates")).on_content(translation::_g("On")).off_content(translation::_g("Off")).is_on(options.allow_preview_updates()).on_toggled(context.callback(UpdateViewMessage::AllowPreviewUpdatesToggled)))),)),))),
        )))
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| UpdateViewMessage::DialogClosed),
        ))
    }
}

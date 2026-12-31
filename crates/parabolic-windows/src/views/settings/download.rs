use crate::controls::{
    error::ErrorDialog,
    settings::{ContentAlignment, SettingsCard, SettingsExpander, SettingsLayout},
};
use parabolic_core::{config, translation};
use std::rc::Rc;
use windows_reactor::{
    Component, ComponentContext, ContentDialogExt, HorizontalAlignment, NumberBox,
    NumberBoxSpinButtonPlacementMode, TextBox, View, ViewContext,
};

#[derive(Debug)]
pub enum DownloadViewMessage {
    DialogClosed,
    LimitDownloadSpeedToggled(bool),
    MaxDownloadsChanged(Option<f64>),
    OverwriteExistingFilesToggled(bool),
    PreventSuspendToggled(bool),
    SpeedLimitChanged(Option<f64>),
    TranslateMetadataToggled(bool),
    UsePartFilesToggled(bool),
    UseSponsorblockToggled(bool),
    YtdlpArgumentsChanged(Rc<str>),
}

#[derive(Debug)]
pub struct DownloadView {
    error: Option<String>,
    speed_limit: i32,
}

impl DownloadView {
    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_limit_download_speed_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_speed_limit(value.then_some(self.speed_limit));
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_max_downloads_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = config::download_options()
                .and_then(|mut options| {
                    options.set_max_number_of_active_downloads(value as i32);
                    config::set_download_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_overwrite_existing_files_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_overwrite_existing_files(value);
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_prevent_suspend_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_prevent_suspend(value);
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_speed_limit_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = config::download_options()
                .and_then(|mut options| {
                    self.speed_limit = value as i32;
                    options.set_speed_limit(Some(self.speed_limit));
                    config::set_download_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_translate_metadata_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_translate_metadata_and_chapters(value);
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_use_part_files_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_use_part_files(value);
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_use_sponsorblock_toggled(&mut self, value: bool) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_use_sponsorblock(value);
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_ytdlp_arguments_changed(&mut self, value: Rc<str>) {
        self.error = config::download_options()
            .and_then(|mut options| {
                options.set_ytdlp_arguments(value.to_string());
                config::set_download_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }
}

impl Component for DownloadView {
    type Input = ContentAlignment;
    type Message = DownloadViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        match config::download_options() {
            Ok(options) => Self {
                error: None,
                speed_limit: options.speed_limit().unwrap_or(1024),
            },
            Err(error) => Self {
                error: Some(error.to_string()),
                speed_limit: 1024,
            },
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            DownloadViewMessage::DialogClosed => self.on_dialog_closed(),
            DownloadViewMessage::LimitDownloadSpeedToggled(value) => {
                self.on_limit_download_speed_toggled(value)
            }
            DownloadViewMessage::MaxDownloadsChanged(value) => self.on_max_downloads_changed(value),
            DownloadViewMessage::OverwriteExistingFilesToggled(value) => {
                self.on_overwrite_existing_files_toggled(value)
            }
            DownloadViewMessage::PreventSuspendToggled(value) => {
                self.on_prevent_suspend_toggled(value)
            }
            DownloadViewMessage::SpeedLimitChanged(value) => self.on_speed_limit_changed(value),
            DownloadViewMessage::TranslateMetadataToggled(value) => {
                self.on_translate_metadata_toggled(value)
            }
            DownloadViewMessage::UsePartFilesToggled(value) => {
                self.on_use_part_files_toggled(value)
            }
            DownloadViewMessage::UseSponsorblockToggled(value) => {
                self.on_use_sponsorblock_toggled(value)
            }
            DownloadViewMessage::YtdlpArgumentsChanged(value) => {
                self.on_ytdlp_arguments_changed(value)
            }
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::download_options().unwrap_or_default();
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Downloads"))
                .cards([
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Max Number of Running Downloads"))
                            .content_alignment(*alignment)
                            .content(
                                NumberBox::new()
                                    .width(140.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .automation_name(translation::_g(
                                        "Max Number of Running Downloads",
                                    ))
                                    .spin_button_placement_mode(
                                        NumberBoxSpinButtonPlacementMode::Inline,
                                    )
                                    .minimum(1.0)
                                    .maximum(10.0)
                                    .small_change(1.0)
                                    .value(f64::from(options.max_number_of_active_downloads()))
                                    .on_value_changed(
                                        context.callback(DownloadViewMessage::MaxDownloadsChanged),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsExpander::new()
                            .header(translation::_g("Limit Download Speed"))
                            .content_alignment(*alignment)
                            .is_expanded(options.speed_limit().is_some())
                            .toggle(
                                options.speed_limit().is_some(),
                                context.callback(DownloadViewMessage::LimitDownloadSpeedToggled),
                            )
                            .items([SettingsCard::new()
                                .header(translation::_g("KiB/s"))
                                .content_alignment(*alignment)
                                .content(
                                    NumberBox::new()
                                        .width(140.0)
                                        .horizontal_alignment(HorizontalAlignment::Left)
                                        .automation_name(translation::_g("Limit Download Speed"))
                                        .is_enabled(options.speed_limit().is_some())
                                        .spin_button_placement_mode(
                                            NumberBoxSpinButtonPlacementMode::Inline,
                                        )
                                        .minimum(512.0)
                                        .maximum(10240.0)
                                        .small_change(512.0)
                                        .value(f64::from(self.speed_limit))
                                        .on_value_changed(
                                            context
                                                .callback(DownloadViewMessage::SpeedLimitChanged),
                                        ),
                                )
                                .is_enabled(options.speed_limit().is_some())]),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Prevent Suspend"))
                            .description(translation::_g(
                                "Keep your computer awake while downloads are running.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.prevent_suspend(),
                                context.callback(DownloadViewMessage::PreventSuspendToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Overwrite Existing Files"))
                            .content_alignment(*alignment)
                            .toggle(
                                options.overwrite_existing_files(),
                                context
                                    .callback(DownloadViewMessage::OverwriteExistingFilesToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Use Part Files"))
                            .description(translation::_g(
                                "Keep unfinished downloads in separate .part files.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.use_part_files(),
                                context.callback(DownloadViewMessage::UsePartFilesToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Use SponsorBlock"))
                            .description(translation::_g(
                                "Cut sponsors, intros and other extras out of YouTube videos.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.use_sponsorblock(),
                                context.callback(DownloadViewMessage::UseSponsorblockToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Translate Metadata and Chapters"))
                            .description(translation::_g(
                                "Request YouTube titles and chapters in the app's language.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.translate_metadata_and_chapters(),
                                context.callback(DownloadViewMessage::TranslateMetadataToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("yt-dlp Arguments"))
                            .description(translation::_g(
                                "Extra arguments to pass to yt-dlp while downloading.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                TextBox::new()
                                    .width(200.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .automation_name(translation::_g("yt-dlp Arguments"))
                                    .text(options.ytdlp_arguments())
                                    .on_text_changed(
                                        context
                                            .callback(DownloadViewMessage::YtdlpArgumentsChanged),
                                    ),
                            ),
                    ),
                ]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| DownloadViewMessage::DialogClosed))
                .into(),
        )
    }
}

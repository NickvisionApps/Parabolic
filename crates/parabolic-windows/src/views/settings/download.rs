use crate::controls::{
    error::ErrorDialog,
    settings::{ContentAlignment, SettingsCard, SettingsExpander, SettingsLayout},
};
use parabolic_core::{config, translation};
use std::rc::Rc;
use windows_reactor::{
    Component, ComponentContext, ContentDialogExt, HorizontalAlignment, NumberBox,
    NumberBoxSpinButtonPlacementMode, TextBox, ToggleSwitch, View, ViewContext,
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
            DownloadViewMessage::DialogClosed => self.error = None,
            message => {
                self.error = config::download_options()
                    .and_then(|mut options| {
                        match message {
                            DownloadViewMessage::LimitDownloadSpeedToggled(value) => {
                                options.set_speed_limit(value.then_some(self.speed_limit))
                            }
                            DownloadViewMessage::MaxDownloadsChanged(Some(value)) => {
                                options.set_max_number_of_active_downloads(value as i32)
                            }
                            DownloadViewMessage::OverwriteExistingFilesToggled(value) => {
                                options.set_overwrite_existing_files(value)
                            }
                            DownloadViewMessage::PreventSuspendToggled(value) => {
                                options.set_prevent_suspend(value)
                            }
                            DownloadViewMessage::SpeedLimitChanged(Some(value)) => {
                                self.speed_limit = value as i32;
                                options.set_speed_limit(Some(self.speed_limit))
                            }
                            DownloadViewMessage::TranslateMetadataToggled(value) => {
                                options.set_translate_metadata_and_chapters(value)
                            }
                            DownloadViewMessage::UsePartFilesToggled(value) => {
                                options.set_use_part_files(value)
                            }
                            DownloadViewMessage::UseSponsorblockToggled(value) => {
                                options.set_use_sponsorblock(value)
                            }
                            DownloadViewMessage::YtdlpArgumentsChanged(value) => {
                                options.set_ytdlp_arguments(value.to_string())
                            }
                            _ => return Ok(()),
                        }
                        config::set_download_options(options)
                    })
                    .err()
                    .map(|error| error.to_string());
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
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g("Limit Download Speed"))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.speed_limit().is_some())
                                    .on_toggled(
                                        context.callback(
                                            DownloadViewMessage::LimitDownloadSpeedToggled,
                                        ),
                                    ),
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
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g("Prevent Suspend"))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.prevent_suspend())
                                    .on_toggled(
                                        context
                                            .callback(DownloadViewMessage::PreventSuspendToggled),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Overwrite Existing Files"))
                            .content_alignment(*alignment)
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g("Overwrite Existing Files"))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.overwrite_existing_files())
                                    .on_toggled(context.callback(
                                        DownloadViewMessage::OverwriteExistingFilesToggled,
                                    )),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Use Part Files"))
                            .description(translation::_g(
                                "Keep unfinished downloads in separate .part files.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g("Use Part Files"))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.use_part_files())
                                    .on_toggled(
                                        context.callback(DownloadViewMessage::UsePartFilesToggled),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Use SponsorBlock"))
                            .description(translation::_g(
                                "Cut sponsors, intros and other extras out of YouTube videos.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g("Use SponsorBlock"))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.use_sponsorblock())
                                    .on_toggled(
                                        context
                                            .callback(DownloadViewMessage::UseSponsorblockToggled),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Translate Metadata and Chapters"))
                            .description(translation::_g(
                                "Request YouTube titles and chapters in the app's language.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                ToggleSwitch::new()
                                    .min_width(0.0)
                                    .automation_name(translation::_g(
                                        "Translate Metadata and Chapters",
                                    ))
                                    .on_content(translation::_g("On"))
                                    .off_content(translation::_g("Off"))
                                    .is_on(options.translate_metadata_and_chapters())
                                    .on_toggled(
                                        context.callback(
                                            DownloadViewMessage::TranslateMetadataToggled,
                                        ),
                                    ),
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

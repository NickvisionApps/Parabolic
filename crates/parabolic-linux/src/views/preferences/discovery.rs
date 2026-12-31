use crate::{controls::error::PrbErrorDialog, helpers::traits::PrbComboRowExt};
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{audio, config, subtitle, translation, video};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbDiscoveryPage;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbDiscoveryPage {
        type ParentType = adw::PreferencesPage;
        type Type = super::PrbDiscoveryPage;

        const NAME: &'static str = "PrbDiscoveryPage";
    }

    impl ObjectImpl for PrbDiscoveryPage {
        fn constructed(&self) {
            self.parent_constructed();
            let page = self.obj().clone();
            page.set_title(&translation::_g("Discovery"));
            page.set_icon_name(Some("edit-find-symbolic"));
            let formats_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Formats"))
                .build();
            match config::discovery_options() {
                Ok(options) => {
                    let video_codec_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Video Codec"))
                        .subtitle(translation::_g(
                            "Offer video formats only with this codec, or fall back to all codecs when none match.",
                        ))
                        .build();
                    video_codec_row.unellipsize();
                    video_codec_row.set_variants(options.preferred_video_codec());
                    video_codec_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_preferred_video_codec_selected(row.selected_variant())
                    ));
                    formats_group.add(&video_codec_row);
                    let frame_rate_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Frame Rate"))
                        .subtitle(translation::_g(
                            "Offer video formats only with this frame rate, or fall back to all frame rates when none match.",
                        ))
                        .build();
                    frame_rate_row.unellipsize();
                    frame_rate_row.set_variants(options.preferred_frame_rate());
                    frame_rate_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_preferred_frame_rate_selected(row.selected_variant())
                    ));
                    formats_group.add(&frame_rate_row);
                    let audio_codec_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Audio Codec"))
                        .subtitle(translation::_g(
                            "Offer audio formats only with this codec, or fall back to all codecs when none match.",
                        ))
                        .build();
                    audio_codec_row.unellipsize();
                    audio_codec_row.set_variants(options.preferred_audio_codec());
                    audio_codec_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_preferred_audio_codec_selected(row.selected_variant())
                    ));
                    formats_group.add(&audio_codec_row);
                    let subtitle_format_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Subtitle Format"))
                        .subtitle(translation::_g(
                            "Save subtitles in this format. Any saves them as VTT.",
                        ))
                        .build();
                    subtitle_format_row.unellipsize();
                    subtitle_format_row.set_variants(options.preferred_subtitle_format());
                    subtitle_format_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page
                            .on_preferred_subtitle_format_selected(row.selected_variant())
                    ));
                    formats_group.add(&subtitle_format_row);
                    let super_resolutions_row = adw::SwitchRow::builder()
                        .title(translation::_g("Include Super Resolution Formats"))
                        .subtitle(translation::_g(
                            "Offer AI-upscaled video formats as well as original ones.",
                        ))
                        .build();
                    super_resolutions_row.set_active(options.include_super_resolutions());
                    super_resolutions_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_include_super_resolutions_toggled(row.is_active())
                    ));
                    formats_group.add(&super_resolutions_row);
                    let auto_subtitles_row = adw::SwitchRow::builder()
                        .title(translation::_g("Include Auto-Generated Subtitles"))
                        .subtitle(translation::_g(
                            "Offer automatically generated subtitles as well as uploaded ones.",
                        ))
                        .build();
                    auto_subtitles_row.set_active(options.include_auto_generated_subtitles());
                    auto_subtitles_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page
                            .on_include_auto_generated_subtitles_toggled(row.is_active())
                    ));
                    formats_group.add(&auto_subtitles_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&formats_group);
            let media_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Media"))
                .build();
            match config::discovery_options() {
                Ok(options) => {
                    let dearrow_row = adw::SwitchRow::builder()
                        .title(translation::_g("Use DeArrow"))
                        .subtitle(translation::_g(
                            "Fetch community-written titles instead of the original titles of YouTube videos.",
                        ))
                        .build();
                    dearrow_row.set_active(options.use_dearrow());
                    dearrow_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_use_dearrow_toggled(row.is_active())
                    ));
                    media_group.add(&dearrow_row);
                    let media_id_row = adw::SwitchRow::builder()
                        .title(translation::_g("Include Media ID in Title"))
                        .subtitle(translation::_g(
                            "Add the media's ID to the end of its title.",
                        ))
                        .build();
                    media_id_row.set_active(options.include_media_id_in_title());
                    media_id_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_include_media_id_in_title_toggled(row.is_active())
                    ));
                    media_group.add(&media_id_row);
                    let limit_characters_row = adw::SwitchRow::builder()
                        .title(translation::_g("Limit Filename Characters"))
                        .subtitle(translation::_g(
                            "Replace characters that Windows does not allow in filenames.",
                        ))
                        .build();
                    limit_characters_row.set_active(options.limit_characters());
                    limit_characters_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_limit_characters_toggled(row.is_active())
                    ));
                    media_group.add(&limit_characters_row);
                    let flatten_row = adw::SwitchRow::builder()
                        .title(translation::_g("Flatten Playlists"))
                        .subtitle(translation::_g(
                            "Discover playlists faster by skipping each video's formats, subtitles and other details.",
                        ))
                        .build();
                    flatten_row.set_active(options.flatten_playlists());
                    flatten_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_flatten_playlists_toggled(row.is_active())
                    ));
                    media_group.add(&flatten_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&media_group);
            let advanced_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Advanced"))
                .build();
            match config::discovery_options() {
                Ok(options) => {
                    let arguments_row = adw::EntryRow::builder()
                        .title(translation::_g("yt-dlp Arguments"))
                        .tooltip_text(translation::_g(
                            "Extra arguments to pass to yt-dlp during discovery.",
                        ))
                        .build();
                    arguments_row.set_text(options.ytdlp_arguments());
                    arguments_row.connect_changed(clone!(
                        #[weak]
                        page,
                        move |row| page.on_ytdlp_arguments_changed(&row.text())
                    ));
                    advanced_group.add(&arguments_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&advanced_group);
        }
    }

    impl PreferencesPageImpl for PrbDiscoveryPage {}

    impl WidgetImpl for PrbDiscoveryPage {}
}

glib::wrapper! {
    pub struct PrbDiscoveryPage(ObjectSubclass<imp::PrbDiscoveryPage>)
        @extends adw::PreferencesPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PrbDiscoveryPage {
    pub fn new() -> Self {
        Self::default()
    }

    fn on_flatten_playlists_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_flatten_playlists(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_include_auto_generated_subtitles_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_include_auto_generated_subtitles(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_include_media_id_in_title_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_include_media_id_in_title(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_include_super_resolutions_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_include_super_resolutions(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_limit_characters_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_limit_characters(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_preferred_audio_codec_selected(&self, audio_codec: Option<audio::Codec>) {
        if let Some(audio_codec) = audio_codec
            && let Err(error) = config::discovery_options().and_then(|mut options| {
                options.set_preferred_audio_codec(audio_codec);
                config::set_discovery_options(options)
            })
        {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_preferred_frame_rate_selected(&self, frame_rate: Option<video::FrameRate>) {
        if let Some(frame_rate) = frame_rate
            && let Err(error) = config::discovery_options().and_then(|mut options| {
                options.set_preferred_frame_rate(frame_rate);
                config::set_discovery_options(options)
            })
        {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_preferred_subtitle_format_selected(&self, subtitle_format: Option<subtitle::Type>) {
        if let Some(subtitle_format) = subtitle_format
            && let Err(error) = config::discovery_options().and_then(|mut options| {
                options.set_preferred_subtitle_format(subtitle_format);
                config::set_discovery_options(options)
            })
        {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_preferred_video_codec_selected(&self, video_codec: Option<video::Codec>) {
        if let Some(video_codec) = video_codec
            && let Err(error) = config::discovery_options().and_then(|mut options| {
                options.set_preferred_video_codec(video_codec);
                config::set_discovery_options(options)
            })
        {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_use_dearrow_toggled(&self, value: bool) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_use_dearrow(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_ytdlp_arguments_changed(&self, value: &str) {
        if let Err(error) = config::discovery_options().and_then(|mut options| {
            options.set_ytdlp_arguments(value);
            config::set_discovery_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }
}

impl Default for PrbDiscoveryPage {
    fn default() -> Self {
        Object::new()
    }
}

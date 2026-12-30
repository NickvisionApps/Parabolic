use crate::controls::error::PrbErrorDialog;
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{audio, config, subtitle, translation, video};
use strum::VariantArray;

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
                    let video_codec_model = gtk::StringList::new(&[]);
                    for video_codec in video::Codec::VARIANTS {
                        video_codec_model.append(&video_codec.to_string());
                    }
                    let video_codec_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Video Codec"))
                        .subtitle(translation::_g(
                            "Offer video formats only with this codec, or fall back to all codecs when none match.",
                        ))
                        .build();
                    if let Some(factory) = video_codec_row
                        .factory()
                        .and_downcast::<gtk::SignalListItemFactory>()
                    {
                        factory.connect_setup(|_, item| {
                            if let Some(label) = item
                                .downcast_ref::<gtk::ListItem>()
                                .and_then(|item| item.child())
                                .and_then(|child| child.first_child())
                                .and_downcast::<gtk::Label>()
                            {
                                label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                            }
                        });
                    }
                    video_codec_row.set_model(Some(&video_codec_model));
                    video_codec_row.set_selected(
                        video::Codec::VARIANTS
                            .iter()
                            .position(|video_codec| *video_codec == options.preferred_video_codec())
                            .unwrap_or_default() as u32,
                    );
                    video_codec_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(video_codec) =
                                video::Codec::VARIANTS.get(row.selected() as usize)
                                && let Err(error) =
                                    config::discovery_options().and_then(|mut options| {
                                        options.set_preferred_video_codec(*video_codec);
                                        config::set_discovery_options(options)
                                    })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    formats_group.add(&video_codec_row);
                    let frame_rate_model = gtk::StringList::new(&[]);
                    for frame_rate in video::FrameRate::VARIANTS {
                        frame_rate_model.append(&frame_rate.to_string());
                    }
                    let frame_rate_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Frame Rate"))
                        .subtitle(translation::_g(
                            "Offer video formats only with this frame rate, or fall back to all frame rates when none match.",
                        ))
                        .build();
                    if let Some(factory) = frame_rate_row
                        .factory()
                        .and_downcast::<gtk::SignalListItemFactory>()
                    {
                        factory.connect_setup(|_, item| {
                            if let Some(label) = item
                                .downcast_ref::<gtk::ListItem>()
                                .and_then(|item| item.child())
                                .and_then(|child| child.first_child())
                                .and_downcast::<gtk::Label>()
                            {
                                label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                            }
                        });
                    }
                    frame_rate_row.set_model(Some(&frame_rate_model));
                    frame_rate_row.set_selected(
                        video::FrameRate::VARIANTS
                            .iter()
                            .position(|frame_rate| *frame_rate == options.preferred_frame_rate())
                            .unwrap_or_default() as u32,
                    );
                    frame_rate_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(frame_rate) =
                                video::FrameRate::VARIANTS.get(row.selected() as usize)
                                && let Err(error) =
                                    config::discovery_options().and_then(|mut options| {
                                        options.set_preferred_frame_rate(*frame_rate);
                                        config::set_discovery_options(options)
                                    })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    formats_group.add(&frame_rate_row);
                    let audio_codec_model = gtk::StringList::new(&[]);
                    for audio_codec in audio::Codec::VARIANTS {
                        audio_codec_model.append(&audio_codec.to_string());
                    }
                    let audio_codec_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Audio Codec"))
                        .subtitle(translation::_g(
                            "Offer audio formats only with this codec, or fall back to all codecs when none match.",
                        ))
                        .build();
                    if let Some(factory) = audio_codec_row
                        .factory()
                        .and_downcast::<gtk::SignalListItemFactory>()
                    {
                        factory.connect_setup(|_, item| {
                            if let Some(label) = item
                                .downcast_ref::<gtk::ListItem>()
                                .and_then(|item| item.child())
                                .and_then(|child| child.first_child())
                                .and_downcast::<gtk::Label>()
                            {
                                label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                            }
                        });
                    }
                    audio_codec_row.set_model(Some(&audio_codec_model));
                    audio_codec_row.set_selected(
                        audio::Codec::VARIANTS
                            .iter()
                            .position(|audio_codec| *audio_codec == options.preferred_audio_codec())
                            .unwrap_or_default() as u32,
                    );
                    audio_codec_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(audio_codec) =
                                audio::Codec::VARIANTS.get(row.selected() as usize)
                                && let Err(error) =
                                    config::discovery_options().and_then(|mut options| {
                                        options.set_preferred_audio_codec(*audio_codec);
                                        config::set_discovery_options(options)
                                    })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    formats_group.add(&audio_codec_row);
                    let subtitle_format_model = gtk::StringList::new(&[]);
                    for subtitle_format in subtitle::Type::VARIANTS {
                        subtitle_format_model.append(&subtitle_format.to_string());
                    }
                    let subtitle_format_row = adw::ComboRow::builder()
                        .title(translation::_g("Preferred Subtitle Format"))
                        .subtitle(translation::_g(
                            "Save subtitles in this format. Any saves them as VTT.",
                        ))
                        .build();
                    if let Some(factory) = subtitle_format_row
                        .factory()
                        .and_downcast::<gtk::SignalListItemFactory>()
                    {
                        factory.connect_setup(|_, item| {
                            if let Some(label) = item
                                .downcast_ref::<gtk::ListItem>()
                                .and_then(|item| item.child())
                                .and_then(|child| child.first_child())
                                .and_downcast::<gtk::Label>()
                            {
                                label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                            }
                        });
                    }
                    subtitle_format_row.set_model(Some(&subtitle_format_model));
                    subtitle_format_row.set_selected(
                        subtitle::Type::VARIANTS
                            .iter()
                            .position(|subtitle_format| {
                                *subtitle_format == options.preferred_subtitle_format()
                            })
                            .unwrap_or_default() as u32,
                    );
                    subtitle_format_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(subtitle_format) =
                                subtitle::Type::VARIANTS.get(row.selected() as usize)
                                && let Err(error) =
                                    config::discovery_options().and_then(|mut options| {
                                        options.set_preferred_subtitle_format(*subtitle_format);
                                        config::set_discovery_options(options)
                                    })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_include_super_resolutions(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_include_auto_generated_subtitles(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_use_dearrow(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_include_media_id_in_title(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_limit_characters(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_flatten_playlists(row.is_active());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
                        move |row| {
                            if let Err(error) =
                                config::discovery_options().and_then(|mut options| {
                                    options.set_ytdlp_arguments(row.text().to_string());
                                    config::set_discovery_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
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
}

impl Default for PrbDiscoveryPage {
    fn default() -> Self {
        Object::new()
    }
}

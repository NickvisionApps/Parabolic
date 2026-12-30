use crate::controls::error::PrbErrorDialog;
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{config, history::Length, translation, window::Theme};
use strum::VariantArray;

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbGeneralPage;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbGeneralPage {
        type ParentType = adw::PreferencesPage;
        type Type = super::PrbGeneralPage;

        const NAME: &'static str = "PrbGeneralPage";
    }

    impl ObjectImpl for PrbGeneralPage {
        fn constructed(&self) {
            self.parent_constructed();
            let page = self.obj().clone();
            page.set_title(&translation::_g("General"));
            page.set_icon_name(Some("emblem-system-symbolic"));
            let window_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Window"))
                .build();
            match config::window_options() {
                Ok(options) => {
                    let theme_model = gtk::StringList::new(&[]);
                    for theme in Theme::VARIANTS {
                        theme_model.append(&theme.to_string());
                    }
                    let theme_row = adw::ComboRow::builder()
                        .title(translation::_g("Theme"))
                        .model(&theme_model)
                        .build();
                    theme_row.set_selected(
                        Theme::VARIANTS
                            .iter()
                            .position(|theme| *theme == options.theme())
                            .unwrap_or_default() as u32,
                    );
                    theme_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(theme) = Theme::VARIANTS.get(row.selected() as usize) {
                                match config::window_options().and_then(|mut options| {
                                    options.set_theme(*theme);
                                    config::set_window_options(options)
                                }) {
                                    Ok(()) => {
                                        adw::StyleManager::default().set_color_scheme(match theme {
                                            Theme::Dark => adw::ColorScheme::ForceDark,
                                            Theme::Light => adw::ColorScheme::ForceLight,
                                            Theme::System => adw::ColorScheme::Default,
                                        })
                                    }
                                    Err(error) => {
                                        PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                                    }
                                }
                            }
                        }
                    ));
                    window_group.add(&theme_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&window_group);
            let translation_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Translation"))
                .build();
            match config::translation_options() {
                Ok(options) => {
                    let language_model = gtk::StringList::new(&[]);
                    language_model.append(&translation::_g("System"));
                    for language in translation::available_languages() {
                        let base = language.split('-').next().unwrap_or_default();
                        language_model.append(&match isolang::Language::from_639_1(base)
                            .or_else(|| isolang::Language::from_639_3(base))
                            .and_then(|value| value.to_autonym())
                        {
                            Some(name) => {
                                if translation::available_languages()
                                    .iter()
                                    .filter(|other| other.split('-').next() == Some(base))
                                    .count()
                                    > 1
                                {
                                    format!("{name} ({language})")
                                } else {
                                    name.to_owned()
                                }
                            }
                            None => language.clone(),
                        });
                    }
                    let language_row = adw::ComboRow::builder()
                        .title(translation::_g("Language"))
                        .subtitle(translation::_g("Restart the app to use the new language."))
                        .model(&language_model)
                        .build();
                    language_row.set_selected(
                        translation::available_languages()
                            .iter()
                            .position(|language| language == options.language())
                            .map_or(0, |index| index + 1) as u32,
                    );
                    language_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::translation_options().and_then(|mut options| {
                                    options.set_language(
                                        (row.selected() as usize)
                                            .checked_sub(1)
                                            .and_then(|index| {
                                                translation::available_languages().get(index)
                                            })
                                            .map_or(
                                                translation::FOLLOW_SYSTEM_LANGUAGE,
                                                String::as_str,
                                            ),
                                    );
                                    config::set_translation_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    translation_group.add(&language_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&translation_group);
            let history_group = adw::PreferencesGroup::builder()
                .title(translation::_g("History"))
                .build();
            match config::history_options() {
                Ok(options) => {
                    let length_model = gtk::StringList::new(&[]);
                    for length in Length::VARIANTS {
                        length_model.append(&length.to_string());
                    }
                    let length_row = adw::ComboRow::builder()
                        .title(translation::_g("Download History Length"))
                        .model(&length_model)
                        .build();
                    length_row.set_selected(
                        Length::VARIANTS
                            .iter()
                            .position(|length| *length == options.length())
                            .unwrap_or_default() as u32,
                    );
                    length_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Some(length) = Length::VARIANTS.get(row.selected() as usize)
                                && let Err(error) =
                                    config::history_options().and_then(|mut options| {
                                        options.set_length(*length);
                                        config::set_history_options(options)
                                    })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    history_group.add(&length_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&history_group);
            let updates_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Updates"))
                .build();
            match config::update_options() {
                Ok(options) => {
                    let check_row = adw::SwitchRow::builder()
                        .title(translation::_g("Automatically Check for Updates"))
                        .build();
                    check_row.set_active(options.automatically_check_for_updates());
                    check_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) = config::update_options().and_then(|mut options| {
                                options.set_automatically_check_for_updates(row.is_active());
                                config::set_update_options(options)
                            }) {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    updates_group.add(&check_row);
                    let preview_row = adw::SwitchRow::builder()
                        .title(translation::_g("Allow Preview Updates"))
                        .subtitle(translation::_g(
                            "Include preview versions of the app and its dependencies, such as yt-dlp nightly builds.",
                        ))
                        .build();
                    preview_row.set_active(options.allow_preview_updates());
                    preview_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) = config::update_options().and_then(|mut options| {
                                options.set_allow_preview_updates(row.is_active());
                                config::set_update_options(options)
                            }) {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    updates_group.add(&preview_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&updates_group);
        }
    }

    impl PreferencesPageImpl for PrbGeneralPage {}

    impl WidgetImpl for PrbGeneralPage {}
}

glib::wrapper! {
    pub struct PrbGeneralPage(ObjectSubclass<imp::PrbGeneralPage>)
        @extends adw::PreferencesPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PrbGeneralPage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for PrbGeneralPage {
    fn default() -> Self {
        Object::new()
    }
}

use crate::{controls::error::PrbErrorDialog, helpers::traits::PrbComboRowExt};
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{config, history, translation, window::Theme};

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
                    let theme_row = adw::ComboRow::builder()
                        .title(translation::_g("Theme"))
                        .build();
                    theme_row.set_variants(options.theme());
                    theme_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_theme_selected(row.selected_variant())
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
                        move |row| page.on_language_selected(row.selected())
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
                    let length_row = adw::ComboRow::builder()
                        .title(translation::_g("Download History Length"))
                        .build();
                    length_row.set_variants(options.length());
                    length_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_length_selected(row.selected_variant())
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
                        move |row| page.on_automatically_check_for_updates_toggled(row.is_active())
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
                        move |row| page.on_allow_preview_updates_toggled(row.is_active())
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

    fn on_allow_preview_updates_toggled(&self, value: bool) {
        if let Err(error) = config::update_options().and_then(|mut options| {
            options.set_allow_preview_updates(value);
            config::set_update_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_automatically_check_for_updates_toggled(&self, value: bool) {
        if let Err(error) = config::update_options().and_then(|mut options| {
            options.set_automatically_check_for_updates(value);
            config::set_update_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_language_selected(&self, index: u32) {
        if let Err(error) = config::translation_options().and_then(|mut options| {
            options.set_language(
                (index as usize)
                    .checked_sub(1)
                    .and_then(|index| translation::available_languages().get(index))
                    .map_or(translation::FOLLOW_SYSTEM_LANGUAGE, String::as_str),
            );
            config::set_translation_options(options)
        }) {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_length_selected(&self, length: Option<history::Length>) {
        if let Some(length) = length
            && let Err(error) = config::history_options().and_then(|mut options| {
                options.set_length(length);
                config::set_history_options(options)
            })
        {
            PrbErrorDialog::new(&error.to_string()).present(Some(self));
        }
    }

    fn on_theme_selected(&self, theme: Option<Theme>) {
        if let Some(theme) = theme {
            match config::window_options().and_then(|mut options| {
                options.set_theme(theme);
                config::set_window_options(options)
            }) {
                Ok(()) => adw::StyleManager::default().set_color_scheme(match theme {
                    Theme::Dark => adw::ColorScheme::ForceDark,
                    Theme::Light => adw::ColorScheme::ForceLight,
                    Theme::System => adw::ColorScheme::Default,
                }),
                Err(error) => PrbErrorDialog::new(&error.to_string()).present(Some(self)),
            }
        }
    }
}

impl Default for PrbGeneralPage {
    fn default() -> Self {
        Object::new()
    }
}

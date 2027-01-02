use crate::controls::error::PrbErrorDialog;
use adw::{
    glib::{self, Object, clone},
    gtk::gio,
    prelude::*,
};
use num_traits::ToPrimitive;
use parabolic_core::{
    aria2, config::Configure, cookies, download, error::Report, network, translation,
};
use std::path::PathBuf;

pub mod imp {
    use crate::{
        controls::error::PrbErrorDialog,
        helpers::traits::{PrbButtonExt, PrbComboRowExt},
    };
    use adw::{
        glib::{self, clone},
        prelude::*,
        subclass::prelude::*,
    };
    use gtk::pango;
    use parabolic_core::{aria2, config::Configure, download, network, translation};
    use std::fmt::Write;

    #[derive(Debug, Default)]
    pub struct PrbDownloadPage;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbDownloadPage {
        type ParentType = adw::PreferencesPage;
        type Type = super::PrbDownloadPage;

        const NAME: &'static str = "PrbDownloadPage";
    }

    impl ObjectImpl for PrbDownloadPage {
        fn constructed(&self) {
            self.parent_constructed();
            let page = self.obj().clone();
            page.set_title(&translation::_g("Downloads"));
            page.set_icon_name(Some("folder-download-symbolic"));
            let mut result = Ok(());
            let downloads_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Downloads"))
                .build();
            match download::Options::load() {
                Ok(options) => {
                    let running_row = adw::SpinRow::with_range(
                        f64::from(*download::MAX_ACTIVE_DOWNLOADS_RANGE.start()),
                        f64::from(*download::MAX_ACTIVE_DOWNLOADS_RANGE.end()),
                        1.0,
                    );
                    running_row.set_title(&translation::_g("Max Number of Running Downloads"));
                    running_row.set_value(f64::from(options.max_number_of_active_downloads()));
                    running_row.connect_value_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_max_downloads_changed(row.value())
                    ));
                    downloads_group.add(&running_row);
                    let limit_row = adw::ExpanderRow::builder()
                        .title(translation::_g("Limit Download Speed"))
                        .show_enable_switch(true)
                        .build();
                    let speed_row = adw::SpinRow::with_range(
                        f64::from(*download::SPEED_LIMIT_RANGE.start()),
                        f64::from(*download::SPEED_LIMIT_RANGE.end()),
                        512.0,
                    );
                    speed_row.set_title(&translation::_g("KiB/s"));
                    speed_row.set_value(f64::from(options.speed_limit().unwrap_or(1024)));
                    limit_row.set_enable_expansion(options.speed_limit().is_some());
                    limit_row.add_row(&speed_row);
                    limit_row.connect_enable_expansion_notify(clone!(
                        #[weak]
                        page,
                        #[weak]
                        speed_row,
                        move |row| page.on_limit_download_speed_toggled(
                            row.enables_expansion(),
                            speed_row.value()
                        )
                    ));
                    speed_row.connect_value_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_speed_limit_changed(row.value())
                    ));
                    downloads_group.add(&limit_row);
                    let suspend_row = adw::SwitchRow::builder()
                        .title(translation::_g("Prevent Suspend"))
                        .subtitle(translation::_g(
                            "Keep your computer awake while downloads are running.",
                        ))
                        .build();
                    suspend_row.set_active(options.prevent_suspend());
                    suspend_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_prevent_suspend_toggled(row.is_active())
                    ));
                    downloads_group.add(&suspend_row);
                    let overwrite_row = adw::SwitchRow::builder()
                        .title(translation::_g("Overwrite Existing Files"))
                        .build();
                    overwrite_row.set_active(options.overwrite_existing_files());
                    overwrite_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_overwrite_existing_files_toggled(row.is_active())
                    ));
                    downloads_group.add(&overwrite_row);
                    let part_files_row = adw::SwitchRow::builder()
                        .title(translation::_g("Use Part Files"))
                        .subtitle(translation::_g(
                            "Keep unfinished downloads in separate .part files.",
                        ))
                        .build();
                    part_files_row.set_active(options.use_part_files());
                    part_files_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_use_part_files_toggled(row.is_active())
                    ));
                    downloads_group.add(&part_files_row);
                    let sponsorblock_row = adw::SwitchRow::builder()
                        .title(translation::_g("Use SponsorBlock"))
                        .subtitle(translation::_g(
                            "Cut sponsors, intros and other extras out of YouTube videos.",
                        ))
                        .build();
                    sponsorblock_row.set_active(options.use_sponsorblock());
                    sponsorblock_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_use_sponsorblock_toggled(row.is_active())
                    ));
                    downloads_group.add(&sponsorblock_row);
                    let translate_row = adw::SwitchRow::builder()
                        .title(translation::_g("Translate Metadata and Chapters"))
                        .subtitle(translation::_g(
                            "Request YouTube titles and chapters in the app's language.",
                        ))
                        .build();
                    translate_row.set_active(options.translate_metadata_and_chapters());
                    translate_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_translate_metadata_toggled(row.is_active())
                    ));
                    downloads_group.add(&translate_row);
                    let arguments_row = adw::EntryRow::builder()
                        .title(translation::_g("yt-dlp Arguments"))
                        .tooltip_text(translation::_g(
                            "Extra arguments to pass to yt-dlp while downloading.",
                        ))
                        .build();
                    arguments_row.set_text(options.ytdlp_arguments());
                    arguments_row.connect_changed(clone!(
                        #[weak]
                        page,
                        move |row| page.on_ytdlp_arguments_changed(&row.text())
                    ));
                    downloads_group.add(&arguments_row);
                }
                Err(error) => result = Err(error),
            }
            page.add(&downloads_group);
            let network_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Network"))
                .build();
            match network::Options::load() {
                Ok(options) => {
                    let browser_row = adw::ComboRow::builder()
                        .title(translation::_g("Cookies from Browser"))
                        .subtitle(translation::_g(
                            "Use your sign-ins from this browser to reach private or age-restricted media.",
                        ))
                        .build();
                    browser_row.unellipsize();
                    browser_row.set_variants(options.cookies_browser());
                    browser_row.connect_selected_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_cookies_browser_selected(row.selected_variant())
                    ));
                    network_group.add(&browser_row);
                    let file_row = adw::ActionRow::builder()
                        .title(translation::_g("Cookies File"))
                        .subtitle(translation::_g(
                            "Use sign-ins from a cookies.txt file. Ignored when a browser is chosen.",
                        ))
                        .build();
                    let file_label = gtk::Label::new(Some(
                        &options
                            .cookies_path()
                            .file_name()
                            .filter(|_| options.cookies_path().is_file())
                            .map_or_else(
                                || translation::_g("No file selected"),
                                |name| name.to_string_lossy().into_owned(),
                            ),
                    ));
                    file_label.set_ellipsize(pango::EllipsizeMode::Middle);
                    file_label.set_max_width_chars(16);
                    file_label.set_width_chars(16);
                    file_label.add_css_class("dimmed");
                    let browse_button = gtk::Button::with_flat_icon(
                        "document-open-symbolic",
                        &translation::_g("Browse"),
                    );
                    let clear_button = gtk::Button::with_flat_icon(
                        "edit-clear-symbolic",
                        &translation::_g("Clear"),
                    );
                    clear_button.set_sensitive(options.cookies_path().is_file());
                    browse_button.connect_clicked(clone!(
                        #[weak]
                        page,
                        #[weak]
                        file_label,
                        #[weak]
                        clear_button,
                        move |_| page.choose_cookies_file(&file_label, &clear_button)
                    ));
                    clear_button.connect_clicked(clone!(
                        #[weak]
                        page,
                        #[weak]
                        file_label,
                        move |button| page.clear_cookies_file(&file_label, button)
                    ));
                    file_row.add_suffix(&file_label);
                    file_row.add_suffix(&browse_button);
                    file_row.add_suffix(&clear_button);
                    network_group.add(&file_row);
                    let system_proxy_url = network::system_proxy_url();
                    let proxy_row = adw::EntryRow::builder()
                        .use_markup(false)
                        .tooltip_text(translation::_g(
                            "Connect to sites through this proxy server.",
                        ))
                        .build();
                    proxy_row.set_text(options.proxy_url());
                    let mut title = translation::_g("Proxy URL");
                    if proxy_row.text().is_empty()
                        && let Some(url) = system_proxy_url.as_deref()
                    {
                        write!(title, " ({url})").ok();
                    }
                    proxy_row.set_title(&title);
                    proxy_row.connect_changed(clone!(
                        #[weak]
                        page,
                        move |row| {
                            page.on_proxy_url_changed(&row.text());
                            let mut title = translation::_g("Proxy URL");
                            if row.text().is_empty()
                                && let Some(url) = system_proxy_url.as_deref()
                            {
                                write!(title, " ({url})").ok();
                            }
                            row.set_title(&title);
                        }
                    ));
                    network_group.add(&proxy_row);
                }
                Err(error) => result = result.and(Err(error)),
            }
            page.add(&network_group);
            let aria_group = adw::PreferencesGroup::builder()
                .title(translation::_g("aria2"))
                .build();
            match aria2::Options::load() {
                Ok(options) => {
                    let aria_row = adw::ExpanderRow::builder()
                        .title(translation::_g("Use aria2c"))
                        .subtitle(translation::_g(
                            "Download with aria2c, which can be faster in some regions.",
                        ))
                        .show_enable_switch(true)
                        .build();
                    aria_row.set_enable_expansion(options.use_aria());
                    let connections_row = adw::SpinRow::with_range(
                        f64::from(*aria2::MAX_CONNECTIONS_RANGE.start()),
                        f64::from(*aria2::MAX_CONNECTIONS_RANGE.end()),
                        1.0,
                    );
                    connections_row.set_title(&translation::_g("Max Connections per Server"));
                    connections_row.set_subtitle(&translation::_g(
                        "The most connections opened to one server at once.",
                    ));
                    connections_row.set_value(f64::from(options.max_connections_per_server()));
                    connections_row.connect_value_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_max_connections_changed(row.value())
                    ));
                    aria_row.add_row(&connections_row);
                    let split_size_row = adw::SpinRow::with_range(
                        f64::from(*aria2::MIN_SPLIT_SIZE_RANGE.start()),
                        f64::from(*aria2::MIN_SPLIT_SIZE_RANGE.end()),
                        1.0,
                    );
                    split_size_row.set_title(&translation::_g("Minimum Split Size (MiB)"));
                    split_size_row.set_subtitle(&translation::_g(
                        "Files smaller than twice this size are not split.",
                    ));
                    split_size_row.set_value(f64::from(options.min_split_size()));
                    split_size_row.connect_value_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_min_split_size_changed(row.value())
                    ));
                    aria_row.add_row(&split_size_row);
                    aria_row.connect_enable_expansion_notify(clone!(
                        #[weak]
                        page,
                        move |row| page.on_use_aria_toggled(row.enables_expansion())
                    ));
                    aria_group.add(&aria_row);
                }
                Err(error) => result = result.and(Err(error)),
            }
            page.add(&aria_group);
            if let Err(error) = result {
                glib::idle_add_local_once(clone!(
                    #[weak]
                    page,
                    move || PrbErrorDialog::new(&error).present(Some(&page))
                ));
            }
        }
    }

    impl PreferencesPageImpl for PrbDownloadPage {}

    impl WidgetImpl for PrbDownloadPage {}
}

glib::wrapper! {
    pub struct PrbDownloadPage(ObjectSubclass<imp::PrbDownloadPage>)
        @extends adw::PreferencesPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PrbDownloadPage {
    pub fn new() -> Self {
        Self::default()
    }

    fn choose_cookies_file(&self, file_label: &gtk::Label, clear_button: &gtk::Button) {
        glib::spawn_future_local(clone!(
            #[weak(rename_to = page)]
            self,
            #[weak]
            file_label,
            #[weak]
            clear_button,
            async move {
                let filter = gtk::FileFilter::new();
                filter.set_name(Some("TXT"));
                filter.add_suffix("txt");
                let filters = gio::ListStore::new::<gtk::FileFilter>();
                filters.append(&filter);
                match gtk::FileDialog::builder()
                    .title(translation::_g("Cookies File"))
                    .filters(&filters)
                    .build()
                    .open_future(page.root().and_downcast_ref::<gtk::Window>())
                    .await
                {
                    Ok(file) => {
                        if let Some(path) = file.path() {
                            match network::Options::configure(|options| {
                                options.set_cookies_path(&path);
                            }) {
                                Ok(()) => {
                                    file_label.set_label(
                                        &path.file_name().unwrap_or_default().to_string_lossy(),
                                    );
                                    clear_button.set_sensitive(true);
                                }
                                Err(error) => PrbErrorDialog::new(&error).present(Some(&page)),
                            }
                        }
                    }
                    Err(error) => {
                        if !error.matches(gtk::DialogError::Dismissed) {
                            PrbErrorDialog::new(Report::from_platform(&error)).present(Some(&page));
                        }
                    }
                }
            }
        ));
    }

    fn clear_cookies_file(&self, file_label: &gtk::Label, clear_button: &gtk::Button) {
        match network::Options::configure(|options| options.set_cookies_path(PathBuf::new())) {
            Ok(()) => {
                file_label.set_label(&translation::_g("No file selected"));
                clear_button.set_sensitive(false);
            }
            Err(error) => PrbErrorDialog::new(&error).present(Some(self)),
        }
    }

    fn on_cookies_browser_selected(&self, browser: Option<cookies::Browser>) {
        if let Some(browser) = browser
            && let Err(error) =
                network::Options::configure(|options| options.set_cookies_browser(browser))
        {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_limit_download_speed_toggled(&self, value: bool, speed_limit: f64) {
        if let Err(error) = download::Options::configure(|options| {
            options
                .set_speed_limit(value.then_some(speed_limit.round().to_i32().unwrap_or_default()));
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_max_connections_changed(&self, value: f64) {
        if let Err(error) = aria2::Options::configure(|options| {
            options.set_max_connections_per_server(value.round().to_i32().unwrap_or_default());
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_max_downloads_changed(&self, value: f64) {
        if let Err(error) = download::Options::configure(|options| {
            options.set_max_number_of_active_downloads(value.round().to_i32().unwrap_or_default());
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_min_split_size_changed(&self, value: f64) {
        if let Err(error) = aria2::Options::configure(|options| {
            options.set_min_split_size(value.round().to_i32().unwrap_or_default());
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_overwrite_existing_files_toggled(&self, value: bool) {
        if let Err(error) = download::Options::configure(|options| {
            options.set_overwrite_existing_files(value);
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_prevent_suspend_toggled(&self, value: bool) {
        if let Err(error) =
            download::Options::configure(|options| options.set_prevent_suspend(value))
        {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_proxy_url_changed(&self, value: &str) {
        if let Err(error) = network::Options::configure(|options| options.set_proxy_url(value)) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_speed_limit_changed(&self, value: f64) {
        if let Err(error) = download::Options::configure(|options| {
            options.set_speed_limit(Some(value.round().to_i32().unwrap_or_default()));
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_translate_metadata_toggled(&self, value: bool) {
        if let Err(error) = download::Options::configure(|options| {
            options.set_translate_metadata_and_chapters(value);
        }) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_use_aria_toggled(&self, value: bool) {
        if let Err(error) = aria2::Options::configure(|options| options.set_use_aria(value)) {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_use_part_files_toggled(&self, value: bool) {
        if let Err(error) =
            download::Options::configure(|options| options.set_use_part_files(value))
        {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_use_sponsorblock_toggled(&self, value: bool) {
        if let Err(error) =
            download::Options::configure(|options| options.set_use_sponsorblock(value))
        {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn on_ytdlp_arguments_changed(&self, value: &str) {
        if let Err(error) =
            download::Options::configure(|options| options.set_ytdlp_arguments(value))
        {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }
}

impl Default for PrbDownloadPage {
    fn default() -> Self {
        Object::new()
    }
}

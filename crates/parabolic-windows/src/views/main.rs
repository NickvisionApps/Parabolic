use crate::{
    controls::{
        error::ErrorDialog, loading::LoadingDialog, markdown::MarkdownDialog,
        settings::ContentAlignment,
    },
    helpers::traits::ViewExt,
    views::{
        home::HomePage,
        keyring::{KeyringPage, KeyringPageInput},
        settings::{SettingsPage, SettingsPageInput},
    },
};
use parabolic_core::{
    app,
    config::Configure,
    debug, deno,
    error::Report,
    process,
    tours::{self, Tour},
    translation, update,
    window::{self, Theme, WindowGeometry},
    ytdlp,
};
use std::{collections::VecDeque, env, fmt::Write, path::PathBuf, process::Command, rc::Rc};
use windows::{
    ApplicationModel::DataTransfer::{Clipboard, DataPackage},
    Foundation::Uri,
    System::Launcher,
    core::HSTRING,
};
use windows_reactor::{
    Border, Button, ButtonStyle, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, EncodedImage, FontIcon, FontWeight, Grid, GridLength,
    HorizontalAlignment, Icon, Image, InfoBar, InfoBarSeverity, Key, Menu, MenuExt, MenuItem,
    NavigationView, NavigationViewBackButtonVisible, NavigationViewItem, Orientation, ProgressRing,
    StackPanel, Symbol, SystemBackdrop, TextAlignment, TextBlock, TextWrapping, Thickness,
    TitleBar, TooltipExt, VerticalAlignment, View, ViewContext, WindowPlacement, WindowSize,
    WindowTheme, WindowTitleBarHeight, WindowVisuals,
};

const ICON_SVG: &[u8] = if env!("CARGO_PKG_VERSION_PRE").is_empty() {
    include_bytes!("../../../../resources/org.nickvision.tubeconverter.svg")
} else {
    include_bytes!("../../../../resources/org.nickvision.tubeconverter-devel.svg")
};

#[derive(Debug)]
enum MainViewDialog {
    About,
    Changelog,
    Debug(String),
    Error(Report),
    Loading,
    UpdateAvailable(Box<update::Release>),
    UpdateDownloading(Box<update::Release>, u64),
}

#[derive(Debug)]
enum MainViewInfoBar {
    DependencyUpdated(Box<update::Release>),
    UpToDate,
}

#[derive(Debug, Clone)]
pub enum MainViewMessage {
    DebuggingInformationLoaded(String),
    DeveloperMenuItemClicked(String),
    DialogClosed(ContentDialogResult),
    HelpMenuItemClicked(String),
    InfoBarClosed,
    KeyringLoadFailed(Report),
    LegalDisclaimerClosed(ContentDialogResult),
    NavigationPaneBackRequested,
    NavigationPaneOpenChanged(bool),
    NavigationPaneTagChanged(Option<String>),
    NavigationPaneToggleRequested,
    ThemeChanged,
    UpdateChecked(Option<update::Release>),
    UpdateDownloaded(Box<update::Release>, PathBuf, process::CancellationToken),
    UpdateDownloadFailed(Report, process::CancellationToken),
    UpdateDownloadProgressed(u64, process::CancellationToken),
    UpdateError(Report),
    WindowPlacementChanged(WindowPlacement),
    WindowResized(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainViewPage {
    Home,
    Keyring,
    Settings,
}

#[derive(Debug)]
pub struct MainView {
    checking_for_updates: bool,
    content_alignment: ContentAlignment,
    dialog: Option<MainViewDialog>,
    download_token: process::CancellationToken,
    info_bar: Option<MainViewInfoBar>,
    navigation_current_page: MainViewPage,
    navigation_page_history: Vec<MainViewPage>,
    navigation_pane_open: bool,
    pending_errors: VecDeque<Report>,
    pending_update: Option<Box<update::Release>>,
    show_legal_disclaimer: bool,
    update_requested: bool,
}

impl MainView {
    fn check_for_updates(&mut self, requested: bool, context: &ComponentContext<Self>) {
        if requested {
            self.info_bar = None;
            self.update_requested = true;
        }
        if self.checking_for_updates {
            return;
        }
        self.checking_for_updates = true;
        context.spawn_background(|_| match app::check_for_updates() {
            Ok(release) => MainViewMessage::UpdateChecked(release),
            Err(error) => MainViewMessage::UpdateError(Report::from(&error)),
        });
    }

    fn complete_changelog_tour(&mut self) {
        if let Err(error) = Tour::Changelog.complete() {
            self.show_error(&error);
        }
    }

    fn copy_debugging_information(&mut self, information: &str) {
        if let Err(error) = DataPackage::new().and_then(|package| {
            package.SetText(&HSTRING::from(information))?;
            Clipboard::SetContent(&package).map(|()| {
                Clipboard::Flush().ok();
            })
        }) {
            self.show_error(Report::from_platform(&error));
        }
    }

    fn download_update(&mut self, release: Box<update::Release>, context: &ComponentContext<Self>) {
        let update = release.as_ref().clone();
        self.download_token = process::CancellationToken::new();
        let token = self.download_token.clone();
        let completion = context.completion();
        context.spawn_background(move |_| {
            let progress_token = token.clone();
            match app::download_update(
                &update,
                &move |value| {
                    _ = completion
                        .clone()
                        .complete(MainViewMessage::UpdateDownloadProgressed(
                            value,
                            progress_token.clone(),
                        ));
                },
                &token,
            ) {
                Ok(path) => MainViewMessage::UpdateDownloaded(Box::new(update), path, token),
                Err(error) => MainViewMessage::UpdateDownloadFailed(Report::from(&error), token),
            }
        });
        self.dialog = Some(MainViewDialog::UpdateDownloading(release, 0));
    }

    fn go_back(&mut self) {
        if let Some(previous_page) = self.navigation_page_history.pop() {
            self.navigation_current_page = previous_page;
        }
    }

    fn on_debugging_information_loaded(&mut self, information: String) {
        if matches!(self.dialog, Some(MainViewDialog::Loading)) {
            self.dialog = Some(MainViewDialog::Debug(information));
        }
    }

    fn on_info_bar_closed(&mut self) {
        self.info_bar = None;
    }

    fn on_keyring_load_failed(&mut self, error: Report) {
        self.go_back();
        self.show_error(error);
    }

    fn on_legal_disclaimer_closed(&mut self, result: ContentDialogResult) {
        self.show_legal_disclaimer = false;
        if result == ContentDialogResult::Primary
            && let Err(error) = Tour::LegalDisclaimer.complete()
        {
            self.show_error(&error);
        }
    }

    const fn on_navigation_pane_open_changed(&mut self, open: bool) {
        self.navigation_pane_open = open;
    }

    fn on_navigation_pane_tag_changed(&mut self, tag: Option<&str>) {
        let page = match tag {
            Some("home") => MainViewPage::Home,
            Some("keyring") => MainViewPage::Keyring,
            Some("settings") => MainViewPage::Settings,
            _ => return,
        };
        if page == self.navigation_current_page {
            return;
        }
        self.navigation_page_history
            .push(self.navigation_current_page);
        self.navigation_current_page = page;
    }

    fn on_update_checked(&mut self, release: Option<update::Release>) {
        if self.update_requested && release.is_none() {
            self.info_bar = Some(MainViewInfoBar::UpToDate);
        }
        self.pending_update = release.map(Box::new);
        self.checking_for_updates = false;
        self.update_requested = false;
    }

    fn on_update_download_failed(&mut self, error: Report, token: &process::CancellationToken) {
        if !token.is_cancelled() {
            self.dialog = Some(MainViewDialog::Error(error));
        }
    }

    fn on_update_download_progressed(&mut self, value: u64, token: &process::CancellationToken) {
        if !token.is_cancelled()
            && let Some(MainViewDialog::UpdateDownloading(_, ref mut progress)) = self.dialog
        {
            *progress = value;
        }
    }

    fn on_update_downloaded(
        &mut self,
        release: Box<update::Release>,
        path: PathBuf,
        context: &ComponentContext<Self>,
        token: &process::CancellationToken,
    ) {
        if !token.is_cancelled() {
            self.dialog = None;
            if release.component() == update::Component::App {
                match Command::new(path).spawn() {
                    Ok(_) => {
                        _ = context.close_window();
                    }
                    Err(error) => self.show_error(&error),
                }
            } else {
                self.info_bar = Some(MainViewInfoBar::DependencyUpdated(release));
            }
        }
    }

    fn on_update_error(&mut self, error: Report) {
        if self.update_requested {
            self.show_error(error);
        }
        self.checking_for_updates = false;
        self.update_requested = false;
    }

    fn on_window_placement_changed(&mut self, placement: WindowPlacement) {
        if let Err(error) = window::Options::configure(|options| {
            options.set_geometry(WindowGeometry::with_position(
                placement.width,
                placement.height,
                placement.x,
                placement.y,
                placement.maximized,
            ));
        }) {
            self.show_error(&error);
        }
    }

    fn on_window_resized(&mut self, width: f64) {
        self.content_alignment = if width < 792.0 {
            ContentAlignment::Vertical
        } else {
            ContentAlignment::Right
        };
    }

    fn reset_tours(&mut self) {
        if let Err(error) = tours::clear_all() {
            self.show_error(&error);
        }
    }

    fn show_debugging_information(&mut self, context: &ComponentContext<Self>) {
        self.dialog = Some(MainViewDialog::Loading);
        context.spawn_background(|_| MainViewMessage::DebuggingInformationLoaded(debug::report()));
    }

    fn show_error(&mut self, error: impl Into<Report>) {
        let error = error.into();
        if self.dialog.is_none() {
            self.dialog = Some(MainViewDialog::Error(error));
            return;
        }
        if !matches!(self.dialog, Some(MainViewDialog::Error(ref shown)) if *shown == error)
            && !self.pending_errors.contains(&error)
        {
            self.pending_errors.push_back(error);
        }
    }

    const fn toggle_navigation_pane(&mut self) {
        self.navigation_pane_open = !self.navigation_pane_open;
    }
}

impl Component for MainView {
    type Input = ();
    type Message = MainViewMessage;

    fn create(_input: &Self::Input, context: &ComponentContext<Self>) -> Self {
        let mut this = Self {
            checking_for_updates: false,
            content_alignment: ContentAlignment::Right,
            dialog: None,
            download_token: process::CancellationToken::default(),
            info_bar: None,
            navigation_current_page: MainViewPage::Home,
            navigation_page_history: Vec::new(),
            navigation_pane_open: true,
            pending_errors: VecDeque::new(),
            pending_update: None,
            show_legal_disclaimer: false,
            update_requested: false,
        };
        match Tour::LegalDisclaimer.is_completed() {
            Ok(complete) => this.show_legal_disclaimer = !complete,
            Err(error) => this.show_error(&error),
        }
        match Tour::Changelog.is_completed_for_version() {
            Ok(true) => {}
            Ok(false) => {
                if this.dialog.is_none() {
                    this.dialog = Some(MainViewDialog::Changelog);
                }
            }
            Err(error) => this.show_error(&error),
        }
        match update::Options::load() {
            Ok(options) => {
                if options.automatically_check_for_updates() {
                    this.check_for_updates(false, context);
                }
            }
            Err(error) => this.show_error(&error),
        }
        this
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            MainViewMessage::DebuggingInformationLoaded(information) => {
                self.on_debugging_information_loaded(information);
            }
            MainViewMessage::DeveloperMenuItemClicked(key) => match key.as_str() {
                "mark-deno-outdated" => deno::mark_outdated(),
                "mark-ytdlp-outdated" => ytdlp::mark_outdated(),
                "reset-tours" => self.reset_tours(),
                _ => {}
            },
            MainViewMessage::DialogClosed(result) => match self.dialog.take() {
                Some(MainViewDialog::Changelog) => self.complete_changelog_tour(),
                Some(MainViewDialog::Debug(information)) => {
                    if result == ContentDialogResult::Primary {
                        self.copy_debugging_information(&information);
                    }
                }
                Some(MainViewDialog::UpdateAvailable(release)) => {
                    if result == ContentDialogResult::Primary {
                        self.download_update(release, context);
                    }
                }
                Some(MainViewDialog::UpdateDownloading(..)) => self.download_token.cancel(),
                Some(
                    MainViewDialog::About | MainViewDialog::Error(_) | MainViewDialog::Loading,
                )
                | None => {}
            },
            MainViewMessage::HelpMenuItemClicked(key) => match key.as_str() {
                "about" => self.dialog = Some(MainViewDialog::About),
                "changelog" => self.dialog = Some(MainViewDialog::Changelog),
                "debugging" => self.show_debugging_information(context),
                "github" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::REPO_URL)) {
                        Launcher::LaunchUriAsync(&uri).ok();
                    }
                }
                "bug" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::ISSUES_URL)) {
                        Launcher::LaunchUriAsync(&uri).ok();
                    }
                }
                "discussions" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::DISCUSSIONS_URL)) {
                        Launcher::LaunchUriAsync(&uri).ok();
                    }
                }
                "updates" => self.check_for_updates(true, context),
                _ => {}
            },
            MainViewMessage::InfoBarClosed => self.on_info_bar_closed(),
            MainViewMessage::KeyringLoadFailed(error) => self.on_keyring_load_failed(error),
            MainViewMessage::LegalDisclaimerClosed(result) => {
                self.on_legal_disclaimer_closed(result);
            }
            MainViewMessage::NavigationPaneBackRequested => self.go_back(),
            MainViewMessage::NavigationPaneOpenChanged(open) => {
                self.on_navigation_pane_open_changed(open);
            }
            MainViewMessage::NavigationPaneTagChanged(tag) => {
                self.on_navigation_pane_tag_changed(tag.as_deref());
            }
            MainViewMessage::NavigationPaneToggleRequested => self.toggle_navigation_pane(),
            MainViewMessage::ThemeChanged => {}
            MainViewMessage::UpdateChecked(release) => self.on_update_checked(release),
            MainViewMessage::UpdateDownloaded(release, path, token) => {
                self.on_update_downloaded(release, path, context, &token);
            }
            MainViewMessage::UpdateDownloadFailed(error, token) => {
                self.on_update_download_failed(error, &token);
            }
            MainViewMessage::UpdateDownloadProgressed(value, token) => {
                self.on_update_download_progressed(value, &token);
            }
            MainViewMessage::UpdateError(error) => self.on_update_error(error),
            MainViewMessage::WindowPlacementChanged(placement) => {
                self.on_window_placement_changed(placement);
            }
            MainViewMessage::WindowResized(width) => self.on_window_resized(width),
        }
        if self.dialog.is_none() {
            self.dialog = self
                .pending_errors
                .pop_front()
                .map(MainViewDialog::Error)
                .or_else(|| {
                    self.pending_update
                        .take()
                        .map(MainViewDialog::UpdateAvailable)
                });
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        context.window_title(translation::_p("AppName", "Parabolic"));
        let window_options = window::Options::load().unwrap_or_default();
        context.window_visuals(
            WindowVisuals::new()
                .backdrop(SystemBackdrop::Mica)
                .theme(match window_options.theme() {
                    Theme::Light => WindowTheme::Light,
                    Theme::Dark => WindowTheme::Dark,
                    Theme::System => WindowTheme::System,
                })
                .initial_placement(WindowPlacement {
                    x: window_options.geometry().x(),
                    y: window_options.geometry().y(),
                    width: window_options.geometry().width(),
                    height: window_options.geometry().height(),
                    maximized: window_options.geometry().is_maximized(),
                })
                .icon(
                    env::current_exe()
                        .unwrap_or_default()
                        .with_file_name("icon.ico")
                        .to_string_lossy(),
                ),
        );
        context.on_window_placement(context.callback(MainViewMessage::WindowPlacementChanged));
        context.on_window_size(
            context.callback(|size: WindowSize| MainViewMessage::WindowResized(size.width)),
        );
        Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .children((
                View::from(
                    TitleBar::new()
                        .grid_row(0)
                        .title(translation::_p("AppName", "Parabolic"))
                        .subtitle(if app::VERSION.pre.is_empty() {
                            String::new()
                        } else {
                            translation::_g("Preview")
                        })
                        .is_pane_toggle_button_visible(true)
                        .is_back_button_visible(true)
                        .is_back_button_enabled(!self.navigation_page_history.is_empty())
                        .icon(Icon::image_svg(EncodedImage::from_static(ICON_SVG)))
                        .preferred_height(WindowTitleBarHeight::Tall)
                        .left_header(if self.update_requested {
                            ProgressRing::new()
                                .width(20.0)
                                .height(20.0)
                                .is_indeterminate(true)
                                .tooltip(translation::_g("Checking for updates\u{2026}"))
                        } else {
                            View::from(Border::new())
                        })
                        .right_header(
                            StackPanel::new()
                                .orientation(Orientation::Horizontal)
                                .spacing(8.0)
                                .children((
                                    if app::VERSION.pre.is_empty() {
                                        View::from(Border::new())
                                    } else {
                                        Button::new()
                                            .style(ButtonStyle::Subtle)
                                            .width(40.0)
                                            .height(44.0)
                                            .margin(2.0)
                                            .padding(0.0)
                                            .automation_name(translation::_g("Developer"))
                                            .content(
                                                FontIcon::new().glyph("\u{E90F}").font_size(16.0),
                                            )
                                            .menu(Menu::new(
                                                [
                                                    MenuItem::item(
                                                        "mark-deno-outdated",
                                                        translation::_g("Mark Deno as Outdated"),
                                                    ),
                                                    MenuItem::item(
                                                        "mark-ytdlp-outdated",
                                                        translation::_g("Mark yt-dlp as Outdated"),
                                                    ),
                                                    MenuItem::item(
                                                        "reset-tours",
                                                        translation::_g("Reset Tours"),
                                                    ),
                                                ],
                                                context.callback(|key: Key| {
                                                    MainViewMessage::DeveloperMenuItemClicked(
                                                        key.as_str().map_or_default(str::to_owned),
                                                    )
                                                }),
                                            ))
                                            .tooltip(translation::_g("Developer"))
                                    },
                                    Button::new()
                                        .style(ButtonStyle::Subtle)
                                        .width(40.0)
                                        .height(44.0)
                                        .margin(2.0)
                                        .padding(0.0)
                                        .automation_name(translation::_g("Help"))
                                        .content(FontIcon::new().glyph("\u{E897}").font_size(16.0))
                                        .menu(Menu::new(
                                            [
                                                MenuItem::item(
                                                    "changelog",
                                                    translation::_g("What's New?"),
                                                ),
                                                MenuItem::item(
                                                    "updates",
                                                    translation::_g("Check for Updates"),
                                                ),
                                                MenuItem::separator("separator-1"),
                                                MenuItem::item(
                                                    "github",
                                                    translation::_g("GitHub Repository"),
                                                ),
                                                MenuItem::item(
                                                    "bug",
                                                    translation::_g("Report a Bug"),
                                                ),
                                                MenuItem::item(
                                                    "discussions",
                                                    translation::_g("Discussions"),
                                                ),
                                                MenuItem::separator("separator-2"),
                                                MenuItem::item(
                                                    "debugging",
                                                    translation::_g("View Debugging Information"),
                                                ),
                                                MenuItem::item(
                                                    "about",
                                                    translation::_p("AppName", "About Parabolic"),
                                                ),
                                            ],
                                            context.callback(|key: Key| {
                                                MainViewMessage::HelpMenuItemClicked(
                                                    key.as_str().map_or_default(str::to_owned),
                                                )
                                            }),
                                        ))
                                        .tooltip(translation::_g("Help")),
                                )),
                        )
                        .on_back_requested(
                            context.message(MainViewMessage::NavigationPaneBackRequested),
                        )
                        .on_pane_toggle_requested(
                            context.message(MainViewMessage::NavigationPaneToggleRequested),
                        ),
                ),
                NavigationView::new()
                    .grid_row(1)
                    .is_pane_toggle_button_visible(false)
                    .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
                    .is_settings_visible(false)
                    .is_pane_open(self.navigation_pane_open)
                    .menu_items((
                        NavigationViewItem::new()
                            .tag("home")
                            .content(translation::_g("Home"))
                            .icon(Symbol::Home)
                            .is_selected(self.navigation_current_page == MainViewPage::Home),
                        NavigationViewItem::new()
                            .tag("keyring")
                            .content(translation::_g("Keyring"))
                            .icon(Symbol::Permissions)
                            .is_selected(self.navigation_current_page == MainViewPage::Keyring),
                    ))
                    .footer_menu_items((NavigationViewItem::new()
                        .tag("settings")
                        .content(translation::_g("Settings"))
                        .icon(Symbol::Setting)
                        .is_selected(self.navigation_current_page == MainViewPage::Settings),))
                    .content(match self.navigation_current_page {
                        MainViewPage::Home => View::component::<HomePage>(()),
                        MainViewPage::Keyring => {
                            View::component::<KeyringPage>(KeyringPageInput::new(
                                self.content_alignment,
                                context.callback(MainViewMessage::KeyringLoadFailed),
                            ))
                        }
                        MainViewPage::Settings => {
                            View::component::<SettingsPage>(SettingsPageInput::new(
                                self.content_alignment,
                                context.message(MainViewMessage::ThemeChanged),
                            ))
                        }
                    })
                    .on_is_pane_open_changed(
                        context.callback(MainViewMessage::NavigationPaneOpenChanged),
                    )
                    .on_selected_tag_changed(context.callback(|tag: Option<Rc<str>>| {
                        MainViewMessage::NavigationPaneTagChanged(tag.map(|t| t.to_string()))
                    }))
                    .content_dialog(if self.show_legal_disclaimer {
                        ContentDialog::new()
                            .is_open(true)
                            .title(translation::_g("Legal Copyright Disclaimer"))
                            .content(
                                StackPanel::new().spacing(12.0).children((
                                    TextBlock::new()
                                        .text(app::disclaimer())
                                        .text_wrapping(TextWrapping::Wrap),
                                    TextBlock::new()
                                        .text(translation::_f(
                                            "Clicking \u{201C}{0}\u{201D} is your acceptance to this disclaimer.",
                                            &[&translation::_g("I understand")],
                                        ))
                                        .text_wrapping(TextWrapping::Wrap),
                                )),
                            )
                            .primary_button_text(translation::_g("I understand"))
                            .default_button(ContentDialogButton::Primary)
                            .on_closed(context.callback(MainViewMessage::LegalDisclaimerClosed))
                    } else {
                        ContentDialog::new()
                    }),
                View::from(
                    InfoBar::new()
                        .grid_row(1)
                        .horizontal_alignment(HorizontalAlignment::Center)
                        .vertical_alignment(VerticalAlignment::Bottom)
                        .margin(Thickness::new(0.0, 0.0, 0.0, 12.0))
                        .severity(InfoBarSeverity::Success)
                        .title(match self.info_bar {
                            Some(MainViewInfoBar::DependencyUpdated(ref release)) => {
                                translation::_f("{0} Updated", &[&release.component()])
                            }
                            _ => translation::_g("No Update Available"),
                        })
                        .message(match self.info_bar {
                            Some(MainViewInfoBar::DependencyUpdated(ref release)) => {
                                translation::_f(
                                    "{0} was updated to {1}.",
                                    &[&release.component(), &release.version()],
                                )
                            }
                            _ => translation::_p(
                                "AppName",
                                "You are running the latest version of Parabolic and its dependencies.",
                            ),
                        })
                        .is_closable(true)
                        .is_open(self.info_bar.is_some())
                        .on_closed(context.message(MainViewMessage::InfoBarClosed)),
                ),
            ))
            .content_dialog(match self.dialog {
                Some(MainViewDialog::About) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("About"))
                    .content(
                        StackPanel::new()
                            .margin(Thickness::new(0.0, 12.0, 0.0, 0.0))
                            .spacing(2.0)
                            .children((
                                Image::new()
                                    .source_svg(EncodedImage::from_static(ICON_SVG))
                                    .width(64.0)
                                    .height(64.0)
                                    .margin(Thickness::new(0.0, 0.0, 0.0, 10.0))
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                TextBlock::new()
                                    .text(translation::_p("AppName", "Parabolic"))
                                    .font_size(20.0)
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                TextBlock::new()
                                    .text(app::description())
                                    .text_wrapping(TextWrapping::Wrap)
                                    .text_alignment(TextAlignment::Center)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                TextBlock::new()
                                    .text(translation::_f("Version {0}", &[&*app::VERSION]))
                                    .font_size(12.0)
                                    .margin(Thickness::new(0.0, 10.0, 0.0, 0.0))
                                    .opacity(0.7)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                TextBlock::new()
                                    .text(app::COPYRIGHT)
                                    .font_size(12.0)
                                    .opacity(0.7)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                TextBlock::new()
                                    .text(app::disclaimer())
                                    .text_wrapping(TextWrapping::Wrap)
                                    .text_alignment(TextAlignment::Center)
                                    .font_size(12.0)
                                    .margin(Thickness::new(0.0, 10.0, 0.0, 0.0))
                                    .opacity(0.7)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                            )),
                    )
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(MainViewDialog::Changelog) => MarkdownDialog::new()
                    .title(translation::_g("What's New?"))
                    .description(translation::_f("Version {0}", &[&*app::VERSION]))
                    .text(app::CHANGELOG)
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::Debug(ref information)) => MarkdownDialog::new()
                    .title(translation::_g("Debugging Information"))
                    .text(information.clone())
                    .primary_button_text(translation::_g("Copy"))
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::Loading) => LoadingDialog::new()
                    .title(translation::_g("Loading Debugging Information"))
                    .description(translation::_g("Scanning your environment\u{2026}"))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::UpdateAvailable(ref release)) => {
                    let description = if release.component() == update::Component::App {
                        translation::_f("Version {0}", &[release.version()])
                    } else {
                        translation::_f(
                            "A dependency has an update available to version {0}.",
                            &[release.version()],
                        )
                    };
                    let mut text = String::new();
                    if release.component() == update::Component::App {
                        text.push_str(&translation::_p(
                            "AppName",
                            "Save your work before downloading. When the download finishes, Parabolic will open the installer and close.",
                        ));
                        text.push_str("\n\n");
                    }
                    text.push_str(release.changelog());
                    write!(
                        text,
                        "\n\n[{}]({})",
                        translation::_g("View on GitHub"),
                        release.release_url()
                    )
                    .ok();
                    MarkdownDialog::new()
                        .title(release.title())
                        .description(description)
                        .text(text)
                        .primary_button_text(translation::_g("Download"))
                        .close_button_text(translation::_g("Cancel"))
                        .default_button(ContentDialogButton::Primary)
                        .on_closed(context.callback(MainViewMessage::DialogClosed))
                        .into()
                }
                Some(MainViewDialog::UpdateDownloading(ref release, ref progress)) => {
                    LoadingDialog::new()
                        .title(match release.component() {
                            update::Component::App => {
                                translation::_p("AppName", "Updating Parabolic")
                            }
                            component @ (update::Component::Deno | update::Component::Ytdlp) => {
                                translation::_f("Updating {0}", &[&component])
                            }
                        })
                        .description(translation::_g("Downloading the new version\u{2026}"))
                        .progress(*progress)
                        .cancellable(true)
                        .on_closed(context.callback(MainViewMessage::DialogClosed))
                        .into()
                }
                None | Some(MainViewDialog::Error(_)) => ContentDialog::new(),
            })
            .error_dialog(
                ErrorDialog::new()
                    .error(if let Some(MainViewDialog::Error(ref error)) = self.dialog {
                        Some(error)
                    } else {
                        None
                    })
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
            )
    }
}

use crate::{
    controls::{
        error::ErrorDialog, loading::LoadingDialog, markdown::MarkdownDialog,
        settings::ContentAlignment,
    },
    views::{
        home::HomePage,
        keyring::KeyringPage,
        settings::{SettingsPage, SettingsPageInput},
    },
};
use parabolic_core::{
    app,
    config::Configure,
    deno, process,
    tours::{self, Tour},
    translation, update,
    window::{self, Theme, WindowGeometry},
    ytdlp,
};
use std::{env, path::PathBuf, process::Command, rc::Rc};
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
    Error(String),
    Loading,
    UpdateAvailable(Box<update::Info>),
    UpdateDownloading(Box<update::Info>, u64),
}

#[derive(Debug)]
enum MainViewInfoBar {
    DependencyUpdated(Box<update::Info>),
    UpToDate,
}

#[derive(Debug, Clone)]
pub enum MainViewMessage {
    DebuggingInformationLoaded(String),
    DeveloperMenuItemClicked(String),
    DialogClosed(ContentDialogResult),
    HelpMenuItemClicked(String),
    InfoBarClosed,
    LegalDisclaimerClosed(ContentDialogResult),
    NavigationPaneBackRequested,
    NavigationPaneOpenChanged(bool),
    NavigationPaneTagChanged(Option<String>),
    NavigationPaneToggleRequested,
    ThemeChanged,
    UpdateChecked(Option<update::Info>),
    UpdateDownloaded(Box<update::Info>, PathBuf, process::CancellationToken),
    UpdateDownloadFailed(String, process::CancellationToken),
    UpdateDownloadProgressed(u64, process::CancellationToken),
    UpdateError(String),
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
    pending_update: Option<Box<update::Info>>,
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
            Ok(info) => MainViewMessage::UpdateChecked(info),
            Err(error) => MainViewMessage::UpdateError(error.to_string()),
        });
    }

    fn complete_changelog_tour(&mut self) {
        if let Err(error) = tours::complete(Tour::Changelog) {
            self.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
    }

    fn copy_debugging_information(&mut self, information: String) {
        if let Err(error) = DataPackage::new().and_then(|package| {
            package.SetText(&HSTRING::from(information))?;
            Clipboard::SetContent(&package).map(|()| {
                let _ = Clipboard::Flush();
            })
        }) {
            self.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
    }

    fn download_update(&mut self, info: Box<update::Info>, context: &ComponentContext<Self>) {
        let update = info.as_ref().clone();
        self.download_token = process::CancellationToken::new();
        let token = self.download_token.clone();
        let completion = context.completion();
        context.spawn_background(move |_| {
            let progress = completion.clone();
            let progress_token = token.clone();
            match app::download_update(
                &update,
                &move |value| {
                    let _ = progress
                        .clone()
                        .complete(MainViewMessage::UpdateDownloadProgressed(
                            value,
                            progress_token.clone(),
                        ));
                },
                &token,
            ) {
                Ok(path) => MainViewMessage::UpdateDownloaded(Box::new(update), path, token),
                Err(error) => MainViewMessage::UpdateDownloadFailed(error.to_string(), token),
            }
        });
        self.dialog = Some(MainViewDialog::UpdateDownloading(info, 0));
    }

    fn go_back(&mut self) {
        if let Some(previous_page) = self.navigation_page_history.pop() {
            self.navigation_current_page = previous_page;
        }
    }

    fn on_debugging_information_loaded(&mut self, information: String) {
        if let Some(MainViewDialog::Loading) = self.dialog {
            self.dialog = Some(MainViewDialog::Debug(information));
        }
    }

    fn on_info_bar_closed(&mut self) {
        self.info_bar = None;
    }

    fn on_legal_disclaimer_closed(&mut self, result: ContentDialogResult) {
        self.show_legal_disclaimer = false;
        if result == ContentDialogResult::Primary
            && let Err(error) = tours::complete(Tour::LegalDisclaimer)
        {
            self.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
    }

    fn on_navigation_pane_open_changed(&mut self, open: bool) {
        self.navigation_pane_open = open;
    }

    fn on_navigation_pane_tag_changed(&mut self, tag: Option<String>) {
        let page = match tag.as_deref() {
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

    fn on_update_checked(&mut self, info: Option<update::Info>) {
        if self.update_requested && info.is_none() {
            self.info_bar = Some(MainViewInfoBar::UpToDate);
        }
        self.pending_update = info.map(Box::new);
        self.checking_for_updates = false;
        self.update_requested = false;
    }

    fn on_update_download_failed(&mut self, error: String, token: process::CancellationToken) {
        if !token.is_cancelled() {
            self.dialog = Some(MainViewDialog::Error(error));
        }
    }

    fn on_update_download_progressed(&mut self, value: u64, token: process::CancellationToken) {
        if !token.is_cancelled()
            && let Some(MainViewDialog::UpdateDownloading(_, progress)) = &mut self.dialog
        {
            *progress = value;
        }
    }

    fn on_update_downloaded(
        &mut self,
        info: Box<update::Info>,
        path: PathBuf,
        context: &ComponentContext<Self>,
        token: process::CancellationToken,
    ) {
        if !token.is_cancelled() {
            self.dialog = None;
            if info.component() == app::Component::App {
                match Command::new(path).spawn() {
                    Ok(_) => {
                        let _ = context.close_window();
                    }
                    Err(error) => self.dialog = Some(MainViewDialog::Error(error.to_string())),
                }
            } else {
                self.info_bar = Some(MainViewInfoBar::DependencyUpdated(info));
            }
        }
    }

    fn on_update_error(&mut self, error: String) {
        if self.update_requested {
            self.dialog = Some(MainViewDialog::Error(error));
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
            ))
        }) {
            self.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
    }

    fn on_window_resized(&mut self, width: f64) {
        self.content_alignment = if width < 792.0 {
            ContentAlignment::Vertical
        } else {
            ContentAlignment::Right
        };
    }

    fn open_discussions(&mut self) {
        if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::DISCUSSIONS_URL)) {
            let _ = Launcher::LaunchUriAsync(&uri);
        }
    }

    fn open_issues(&mut self) {
        if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::ISSUES_URL)) {
            let _ = Launcher::LaunchUriAsync(&uri);
        }
    }

    fn open_repository(&mut self) {
        if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::REPO_URL)) {
            let _ = Launcher::LaunchUriAsync(&uri);
        }
    }

    fn reset_tours(&mut self) {
        if let Err(error) = tours::clear_all() {
            self.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
    }

    fn show_debugging_information(&mut self, context: &ComponentContext<Self>) {
        self.dialog = Some(MainViewDialog::Loading);
        context.spawn_background(|_| {
            MainViewMessage::DebuggingInformationLoaded(app::debugging_information())
        });
    }

    fn toggle_navigation_pane(&mut self) {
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
            pending_update: None,
            show_legal_disclaimer: false,
            update_requested: false,
        };
        if let Err(error) = translation::use_user_language() {
            this.dialog = Some(MainViewDialog::Error(error.to_string()));
        }
        match tours::is_completed(Tour::LegalDisclaimer, false) {
            Ok(complete) => this.show_legal_disclaimer = !complete,
            Err(error) => this.dialog = Some(MainViewDialog::Error(error.to_string())),
        }
        match tours::is_completed(Tour::Changelog, true) {
            Ok(true) => {}
            Ok(false) => {
                if this.dialog.is_none() {
                    this.dialog = Some(MainViewDialog::Changelog);
                }
            }
            Err(error) => this.dialog = Some(MainViewDialog::Error(error.to_string())),
        }
        match update::Options::load() {
            Ok(options) => {
                if options.automatically_check_for_updates() {
                    this.check_for_updates(false, context);
                }
            }
            Err(error) => this.dialog = Some(MainViewDialog::Error(error.to_string())),
        }
        this
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            MainViewMessage::DebuggingInformationLoaded(information) => {
                self.on_debugging_information_loaded(information)
            }
            MainViewMessage::DeveloperMenuItemClicked(key) => match key.as_str() {
                "mark-deno-outdated" => deno::mark_outdated(),
                "mark-ytdlp-outdated" => ytdlp::mark_outdated(),
                "reset-tours" => self.reset_tours(),
                _ => {}
            },
            MainViewMessage::DialogClosed(result) => match self.dialog.take() {
                Some(MainViewDialog::Changelog) => self.complete_changelog_tour(),
                Some(MainViewDialog::Debug(information))
                    if result == ContentDialogResult::Primary =>
                {
                    self.copy_debugging_information(information)
                }
                Some(MainViewDialog::UpdateAvailable(info))
                    if result == ContentDialogResult::Primary =>
                {
                    self.download_update(info, context)
                }
                Some(MainViewDialog::UpdateDownloading(..)) => self.download_token.cancel(),
                _ => {}
            },
            MainViewMessage::HelpMenuItemClicked(key) => match key.as_str() {
                "about" => self.dialog = Some(MainViewDialog::About),
                "changelog" => self.dialog = Some(MainViewDialog::Changelog),
                "debugging" => self.show_debugging_information(context),
                "github" => self.open_repository(),
                "bug" => self.open_issues(),
                "discussions" => self.open_discussions(),
                "updates" => self.check_for_updates(true, context),
                _ => {}
            },
            MainViewMessage::InfoBarClosed => self.on_info_bar_closed(),
            MainViewMessage::LegalDisclaimerClosed(result) => {
                self.on_legal_disclaimer_closed(result)
            }
            MainViewMessage::NavigationPaneBackRequested => self.go_back(),
            MainViewMessage::NavigationPaneOpenChanged(open) => {
                self.on_navigation_pane_open_changed(open)
            }
            MainViewMessage::NavigationPaneTagChanged(tag) => {
                self.on_navigation_pane_tag_changed(tag)
            }
            MainViewMessage::NavigationPaneToggleRequested => self.toggle_navigation_pane(),
            MainViewMessage::ThemeChanged => {}
            MainViewMessage::UpdateChecked(info) => self.on_update_checked(info),
            MainViewMessage::UpdateDownloaded(info, path, token) => {
                self.on_update_downloaded(info, path, context, token)
            }
            MainViewMessage::UpdateDownloadFailed(error, token) => {
                self.on_update_download_failed(error, token)
            }
            MainViewMessage::UpdateDownloadProgressed(value, token) => {
                self.on_update_download_progressed(value, token)
            }
            MainViewMessage::UpdateError(error) => self.on_update_error(error),
            MainViewMessage::WindowPlacementChanged(placement) => {
                self.on_window_placement_changed(placement)
            }
            MainViewMessage::WindowResized(width) => self.on_window_resized(width),
        }
        if self.dialog.is_none()
            && let Some(info) = self.pending_update.take()
        {
            self.dialog = Some(MainViewDialog::UpdateAvailable(info));
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let window_options = window::Options::load().unwrap_or_default();
        context.window_title(translation::_p("AppName", "Parabolic"));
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
                TitleBar::new()
                    .grid_row(0)
                    .title(translation::_p("AppName", "Parabolic"))
                    .subtitle(if !app::VERSION.pre.is_empty() {
                        translation::_g("Preview")
                    } else {
                        String::new()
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
                            .tooltip(translation::_g("Checking for updates…"))
                    } else {
                        View::from(Border::new())
                    })
                    .right_header(
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .spacing(8.0)
                            .children((
                                if !app::VERSION.pre.is_empty() {
                                    Button::new()
                                        .style(ButtonStyle::Subtle)
                                        .width(40.0)
                                        .height(44.0)
                                        .margin(2.0)
                                        .padding(0.0)
                                        .automation_name(translation::_g("Developer"))
                                        .content(FontIcon::new().glyph("\u{E90F}").font_size(16.0))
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
                                                    key.as_str().map_or_default(|s| s.to_owned()),
                                                )
                                            }),
                                        ))
                                        .tooltip(translation::_g("Developer"))
                                } else {
                                    View::from(Border::new())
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
                                            MenuItem::item("bug", translation::_g("Report a Bug")),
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
                                                key.as_str().map_or_default(|s| s.to_owned()),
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
                            View::component::<KeyringPage>(self.content_alignment)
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
                                        .text(translation::_p(
                                            "AppName",
                                            "Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.",
                                        ))
                                        .text_wrapping(TextWrapping::Wrap),
                                    TextBlock::new()
                                        .text(translation::_f(
                                            "Clicking '{0}' is your acceptance to this disclaimer.",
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
                InfoBar::new()
                    .grid_row(1)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .vertical_alignment(VerticalAlignment::Bottom)
                    .margin(Thickness::new(0.0, 0.0, 0.0, 12.0))
                    .severity(InfoBarSeverity::Success)
                    .title(match &self.info_bar {
                        Some(MainViewInfoBar::DependencyUpdated(info)) => translation::_f(
                            "{0} Updated",
                            &[&if info.component() == app::Component::Deno {
                                "Deno"
                            } else {
                                "yt-dlp"
                            }],
                        ),
                        _ => translation::_g("No Update Available"),
                    })
                    .message(match &self.info_bar {
                        Some(MainViewInfoBar::DependencyUpdated(info)) => translation::_f(
                            "{0} was updated to {1}.",
                            &[
                                &if info.component() == app::Component::Deno {
                                    "Deno"
                                } else {
                                    "yt-dlp"
                                },
                                info.version(),
                            ],
                        ),
                        _ => translation::_p(
                            "AppName",
                            "You are running the latest version of Parabolic and its dependencies.",
                        ),
                    })
                    .is_closable(true)
                    .is_open(self.info_bar.is_some())
                    .on_closed(context.message(MainViewMessage::InfoBarClosed)),
            ))
            .content_dialog(match &self.dialog {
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
                                    .text(translation::_g("Download web video and audio"))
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
                Some(MainViewDialog::Debug(information)) => MarkdownDialog::new()
                    .title(translation::_g("Debugging Information"))
                    .text(information.clone())
                    .primary_button_text(translation::_g("Copy"))
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::Error(error)) => ErrorDialog::new()
                    .error(Some(error))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::Loading) => LoadingDialog::new()
                    .title(translation::_g("Loading Debugging Information"))
                    .description(translation::_g("Scanning your environment…"))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(MainViewDialog::UpdateAvailable(info)) => {
                    let mut description = if info.component() == app::Component::App {
                        translation::_f("Version {0}", &[info.version()])
                    } else {
                        translation::_f(
                            "A dependency has an update available to version {0}.",
                            &[info.version()],
                        )
                    };
                    if info.is_prerelease() {
                        description = translation::_f("Preview | {0}", &[&description]);
                    }
                    let mut text = String::new();
                    if info.component() == app::Component::App {
                        text +=
                            &translation::_p(
                                "AppName",
                                "Save your work before downloading. When the download finishes, Parabolic will open the installer and close.",
                            );
                        text += "\n\n";
                    }
                    text += info.changelog();
                    text += &format!(
                        "\n\n[{}]({})",
                        translation::_g("View on GitHub"),
                        info.release_url()
                    );
                    MarkdownDialog::new()
                        .title(match info.component() {
                            app::Component::App => translation::_p("AppName", "Parabolic"),
                            app::Component::Deno => "Deno".to_owned(),
                            app::Component::Ytdlp => "yt-dlp".to_owned(),
                        })
                        .description(description)
                        .text(text)
                        .primary_button_text(translation::_g("Download"))
                        .close_button_text(translation::_g("Cancel"))
                        .default_button(ContentDialogButton::Primary)
                        .on_closed(context.callback(MainViewMessage::DialogClosed))
                        .into()
                }
                Some(MainViewDialog::UpdateDownloading(info, progress)) => LoadingDialog::new()
                    .title(match info.component() {
                        app::Component::App => translation::_p("AppName", "Updating Parabolic"),
                        app::Component::Deno => translation::_f("Updating {0}", &[&"Deno"]),
                        app::Component::Ytdlp => translation::_f("Updating {0}", &[&"yt-dlp"]),
                    })
                    .description(translation::_g("Downloading the new version…"))
                    .progress(*progress)
                    .cancellable(true)
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                None => ContentDialog::new(),
            })
    }
}

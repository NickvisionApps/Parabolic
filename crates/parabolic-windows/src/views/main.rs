use crate::{
    controls::{
        error::ErrorDialog, loading::LoadingDialog, markdown::MarkdownLabel,
        settings::ContentAlignment,
    },
    views::{
        home::HomePage,
        settings::{SettingsPage, SettingsPageInput},
    },
};
use parabolic_core::{
    app, config, deno, process,
    tours::{self, Tour},
    translation, update,
    window::{Theme, WindowGeometry},
    ytdlp,
};
use std::{cell::Cell, path::PathBuf, process::Command, rc::Rc};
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
    ScrollBarVisibility, ScrollViewer, StackPanel, Symbol, SystemBackdrop, TextAlignment,
    TextBlock, TextWrapping, Thickness, TitleBar, TooltipExt, VerticalAlignment, View, ViewContext,
    WindowPlacement, WindowSize, WindowTheme, WindowTitleBarHeight, WindowVisuals,
};

#[derive(Debug)]
pub enum Dialog {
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
    LegalDisclaimerClosed(ContentDialogResult),
    HelpMenuItemClicked(String),
    InfoBarClosed,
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
    Settings,
}

#[derive(Debug)]
pub struct MainView {
    checking_for_updates: bool,
    content_alignment: ContentAlignment,
    dialog: Option<Dialog>,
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

    fn download_update(&mut self, info: update::Info, context: &ComponentContext<Self>) {
        self.download_token = process::CancellationToken::new();
        let token = self.download_token.clone();
        let completion = context.completion();
        context.spawn_background(move |_| {
            let progress = completion.clone();
            let progress_token = token.clone();
            let percent = Cell::new(0);
            match app::download_update(
                &info,
                &move |downloaded, total| {
                    if let Some(value) = (downloaded * 100).checked_div(total)
                        && value != percent.get()
                    {
                        percent.set(value);
                        let _ =
                            progress
                                .clone()
                                .complete(MainViewMessage::UpdateDownloadProgressed(
                                    value,
                                    progress_token.clone(),
                                ));
                    }
                },
                &token,
            ) {
                Ok(path) => MainViewMessage::UpdateDownloaded(Box::new(info), path, token),
                Err(error) => MainViewMessage::UpdateDownloadFailed(error.to_string(), token),
            }
        });
    }
}

impl Component for MainView {
    type Input = ();
    type Message = MainViewMessage;

    fn create(_input: &Self::Input, context: &ComponentContext<Self>) -> Self {
        if let Err(error) = translation::use_user_language() {
            return Self {
                checking_for_updates: false,
                content_alignment: ContentAlignment::Right,
                dialog: Some(Dialog::Error(error.to_string())),
                download_token: process::CancellationToken::default(),
                info_bar: None,
                navigation_current_page: MainViewPage::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                pending_update: None,
                show_legal_disclaimer: false,
                update_requested: false,
            };
        }
        match config::update_options() {
            Ok(options) => {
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
                match tours::is_completed(Tour::LegalDisclaimer, false) {
                    Ok(complete) => this.show_legal_disclaimer = !complete,
                    Err(error) => this.dialog = Some(Dialog::Error(error.to_string())),
                }
                match tours::is_completed(Tour::Changelog, true) {
                    Ok(true) => {}
                    Ok(false) => this.dialog = Some(Dialog::Changelog),
                    Err(error) => this.dialog = Some(Dialog::Error(error.to_string())),
                }
                if options.automatically_check_for_updates() {
                    this.check_for_updates(false, context);
                }
                this
            }
            Err(error) => Self {
                checking_for_updates: false,
                content_alignment: ContentAlignment::Right,
                dialog: Some(Dialog::Error(error.to_string())),
                download_token: process::CancellationToken::default(),
                info_bar: None,
                navigation_current_page: MainViewPage::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                pending_update: None,
                show_legal_disclaimer: false,
                update_requested: false,
            },
        }
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            MainViewMessage::DebuggingInformationLoaded(information) => {
                if let Some(Dialog::Loading) = self.dialog {
                    self.dialog = Some(Dialog::Debug(information));
                }
            }
            MainViewMessage::DeveloperMenuItemClicked(key) => match key.as_str() {
                "mark-deno-outdated" => deno::mark_outdated(),
                "mark-ytdlp-outdated" => ytdlp::mark_outdated(),
                "reset-tours" => {
                    if let Err(error) = tours::clear_all() {
                        self.dialog = Some(Dialog::Error(error.to_string()));
                    }
                }
                _ => {}
            },
            MainViewMessage::DialogClosed(result) => {
                self.dialog = match self.dialog.take() {
                    Some(Dialog::Changelog) => match tours::complete(Tour::Changelog) {
                        Ok(()) => None,
                        Err(error) => Some(Dialog::Error(error.to_string())),
                    },
                    Some(Dialog::Debug(information)) if result == ContentDialogResult::Primary => {
                        match DataPackage::new().and_then(|package| {
                            package.SetText(&HSTRING::from(information))?;
                            Clipboard::SetContent(&package).map(|()| {
                                let _ = Clipboard::Flush();
                            })
                        }) {
                            Ok(()) => None,
                            Err(error) => Some(Dialog::Error(error.to_string())),
                        }
                    }
                    Some(Dialog::UpdateAvailable(info))
                        if result == ContentDialogResult::Primary =>
                    {
                        self.download_update(info.as_ref().clone(), context);
                        Some(Dialog::UpdateDownloading(info, 0))
                    }
                    Some(Dialog::UpdateDownloading(..)) => {
                        self.download_token.cancel();
                        None
                    }
                    _ => None,
                }
            }
            MainViewMessage::LegalDisclaimerClosed(result) => {
                self.show_legal_disclaimer = false;
                if result == ContentDialogResult::Primary
                    && let Err(error) = tours::complete(Tour::LegalDisclaimer)
                {
                    self.dialog = Some(Dialog::Error(error.to_string()));
                }
            }
            MainViewMessage::HelpMenuItemClicked(key) => match key.as_str() {
                "about" => self.dialog = Some(Dialog::About),
                "changelog" => self.dialog = Some(Dialog::Changelog),
                "debugging" => {
                    self.dialog = Some(Dialog::Loading);
                    context.spawn_background(|_| {
                        MainViewMessage::DebuggingInformationLoaded(app::debugging_information())
                    });
                }
                "github" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::REPO_URL)) {
                        let _ = Launcher::LaunchUriAsync(&uri);
                    }
                }
                "bug" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::ISSUES_URL)) {
                        let _ = Launcher::LaunchUriAsync(&uri);
                    }
                }
                "discussions" => {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(app::DISCUSSIONS_URL)) {
                        let _ = Launcher::LaunchUriAsync(&uri);
                    }
                }
                "updates" => self.check_for_updates(true, context),
                _ => {}
            },
            MainViewMessage::InfoBarClosed => self.info_bar = None,
            MainViewMessage::NavigationPaneBackRequested => {
                if let Some(previous_page) = self.navigation_page_history.pop() {
                    self.navigation_current_page = previous_page;
                }
            }
            MainViewMessage::NavigationPaneOpenChanged(open) => self.navigation_pane_open = open,
            MainViewMessage::NavigationPaneTagChanged(tag) => {
                let page = match tag.as_deref() {
                    Some("home") => MainViewPage::Home,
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
            MainViewMessage::NavigationPaneToggleRequested => {
                self.navigation_pane_open = !self.navigation_pane_open
            }
            MainViewMessage::ThemeChanged => {}
            MainViewMessage::UpdateChecked(info) => {
                if self.update_requested && info.is_none() {
                    self.info_bar = Some(MainViewInfoBar::UpToDate);
                }
                self.pending_update = info.map(Box::new);
                self.checking_for_updates = false;
                self.update_requested = false;
            }
            MainViewMessage::UpdateDownloaded(info, path, token) => {
                if !token.is_cancelled() {
                    self.dialog = None;
                    if info.owner() == app::REPO_OWNER {
                        match Command::new(path).spawn() {
                            Ok(_) => {
                                let _ = context.close_window();
                            }
                            Err(error) => self.dialog = Some(Dialog::Error(error.to_string())),
                        }
                    } else {
                        self.info_bar = Some(MainViewInfoBar::DependencyUpdated(info));
                    }
                }
            }
            MainViewMessage::UpdateDownloadFailed(error, token) => {
                if !token.is_cancelled() {
                    self.dialog = Some(Dialog::Error(error));
                }
            }
            MainViewMessage::UpdateDownloadProgressed(value, token) => {
                if !token.is_cancelled()
                    && let Some(Dialog::UpdateDownloading(_, progress)) = &mut self.dialog
                {
                    *progress = value;
                }
            }
            MainViewMessage::UpdateError(error) => {
                if self.update_requested {
                    self.dialog = Some(Dialog::Error(error));
                }
                self.checking_for_updates = false;
                self.update_requested = false;
            }
            MainViewMessage::WindowPlacementChanged(placement) => match config::window_options() {
                Ok(mut options) => {
                    options.set_geometry(WindowGeometry::with_position(
                        placement.width,
                        placement.height,
                        placement.x,
                        placement.y,
                        placement.maximized,
                    ));
                    if let Err(error) = config::set_window_options(options) {
                        self.dialog = Some(Dialog::Error(error.to_string()));
                    }
                }
                Err(error) => self.dialog = Some(Dialog::Error(error.to_string())),
            },
            MainViewMessage::WindowResized(width) => {
                self.content_alignment = if width < 792.0 {
                    ContentAlignment::Vertical
                } else {
                    ContentAlignment::Right
                }
            }
        }
        if self.dialog.is_none()
            && let Some(info) = self.pending_update.take()
        {
            self.dialog = Some(Dialog::UpdateAvailable(info));
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let window_options = config::window_options().unwrap_or_default();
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
                .icon(app::icon_ico_path().to_string_lossy()),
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
                    .icon(Icon::image_svg(EncodedImage::from_static(app::ICON_SVG)))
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
                                        .content(FontIcon::new().glyph("\u{E756}").font_size(16.0))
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
                                    .content(FontIcon::new().glyph("\u{E897}").font_size(16.0))
                                    .menu(Menu::new(
                                        [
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
                                                "changelog",
                                                translation::_g("What's New?"),
                                            ),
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
                    .menu_items((NavigationViewItem::new()
                        .tag("home")
                        .content(translation::_g("Home"))
                        .icon(Symbol::Home)
                        .is_selected(self.navigation_current_page == MainViewPage::Home),))
                    .footer_menu_items((NavigationViewItem::new()
                        .tag("settings")
                        .content(translation::_g("Settings"))
                        .icon(Symbol::Setting)
                        .is_selected(self.navigation_current_page == MainViewPage::Settings),))
                    .content(match self.navigation_current_page {
                        MainViewPage::Home => View::component::<HomePage>(()),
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
                            .content(StackPanel::new().spacing(12.0).children((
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
                            )))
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
                            &[&if info.owner() == "denoland" { "Deno" } else { "yt-dlp" }],
                        ),
                        _ => translation::_g("No Update Available"),
                    })
                    .message(match &self.info_bar {
                        Some(MainViewInfoBar::DependencyUpdated(info)) => translation::_f(
                            "{0} was updated to version {1}.",
                            &[
                                &if info.owner() == "denoland" { "Deno" } else { "yt-dlp" },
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
                Some(Dialog::About) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("About"))
                    .content(
                        StackPanel::new()
                            .margin(Thickness::new(0.0, 12.0, 0.0, 0.0))
                            .spacing(2.0)
                            .children((
                                Image::new()
                                    .source_svg(EncodedImage::from_static(app::ICON_SVG))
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
                Some(Dialog::Changelog) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_f(
                        "What's New? ({0})",
                        &[&*app::VERSION],
                    ))
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                MarkdownLabel::new()
                                    .text(app::CHANGELOG)
                                    .margin(Thickness::new(0.0, 0.0, 16.0, 0.0)),
                            ),
                    )
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(Dialog::Debug(information)) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("Debugging Information"))
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                MarkdownLabel::new()
                                    .text(information.clone())
                                    .margin(Thickness::new(0.0, 0.0, 16.0, 0.0)),
                            ),
                    )
                    .primary_button_text(translation::_g("Copy"))
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(Dialog::Error(error)) => ErrorDialog::new()
                    .error(Some(error.clone()))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(Dialog::Loading) => LoadingDialog::new()
                    .title(translation::_g("Loading Debugging Information"))
.subtitle(translation::_g("Scanning your environment…"))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                Some(Dialog::UpdateAvailable(info)) => ContentDialog::new()
                    .is_open(true)
                    .title(match info.owner() {
                        "denoland" => "Deno".to_owned(),
                        "yt-dlp" => "yt-dlp".to_owned(),
                        _ => translation::_p("AppName", "Parabolic"),
                    })
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                StackPanel::new()
                                    .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                                    .spacing(12.0)
                                    .children((
                                        TextBlock::new()
                                            .text(match (
                                                info.is_prerelease(),
                                                info.owner() == app::REPO_OWNER,
                                            ) {
                                                (false, false) => translation::_f(
                                                    "A dependency has an update available to version {0}.",
                                                    &[info.version()],
                                                ),
                                                (false, true) => {
                                                    translation::_f("Version {0}", &[info.version()])
                                                }
                                                (true, false) => translation::_f(
                                                    "Preview | {0}",
                                                    &[&translation::_f(
                                                        "A dependency has an update available to version {0}.",
                                                        &[info.version()],
                                                    )],
                                                ),
                                                (true, true) => translation::_f(
                                                    "Preview | {0}",
                                                    &[&translation::_f(
                                                        "Version {0}",
                                                        &[info.version()],
                                                    )],
                                                ),
                                            })
                                            .text_wrapping(TextWrapping::Wrap)
                                            .opacity(0.7),
                                        if info.owner() == app::REPO_OWNER {
                                            TextBlock::new()
                                                .text(translation::_p(
                                                    "AppName",
                                                    "Save your work before downloading. When the download finishes, Parabolic will open the installer and close.",
                                                ))
                                                .text_wrapping(TextWrapping::Wrap)
                                                .into()
                                        } else {
                                            View::from(Border::new())
                                        },
                                        MarkdownLabel::new().text(format!(
                                            "{}\n\n[{}](https://github.com/{}/{}/releases/tag/{})",
                                            info.changelog(),
                                            translation::_g("View on GitHub"),
                                            info.owner(),
                                            info.repository(),
                                            info.tag()
                                        )),
                                    )),
                            ),
                    )
                    .primary_button_text(translation::_g("Download"))
                    .close_button_text(translation::_g("Cancel"))
                    .default_button(ContentDialogButton::Primary)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(Dialog::UpdateDownloading(info, progress)) => LoadingDialog::new()
                    .title(match info.owner() {
"denoland" => translation::_f("Updating {0}", &[&"Deno"]),
"yt-dlp" => translation::_f("Updating {0}", &[&"yt-dlp"]),
_ => translation::_p("AppName", "Updating Parabolic"),
})
.subtitle(translation::_g("Downloading the new version…"))
                    .progress(*progress)
                    .cancellable(true)
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                None => ContentDialog::new(),
            })
    }
}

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
    app, config,
    tours::{self, Tour},
    translation, update,
    window::{Theme, WindowGeometry},
};
use std::rc::Rc;
use windows::{
    ApplicationModel::DataTransfer::{Clipboard, DataPackage},
    Foundation::Uri,
    System::Launcher,
    core::HSTRING,
};
use windows_reactor::{
    Border, Button, ButtonStyle, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, EncodedImage, FontIcon, FontWeight, Grid, GridLength,
    HorizontalAlignment, Icon, Image, Key, Menu, MenuExt, MenuItem, NavigationView,
    NavigationViewBackButtonVisible, NavigationViewItem, ProgressRing, ScrollBarVisibility,
    ScrollViewer, StackPanel, Symbol, SystemBackdrop, TextAlignment, TextBlock, TextWrapping,
    Thickness, TitleBar, TooltipExt, View, ViewContext, WindowPlacement, WindowSize, WindowTheme,
    WindowTitleBarHeight, WindowVisuals,
};

#[derive(Debug)]
pub enum Dialog {
    About,
    Changelog,
    Debug(String),
    Error(String),
    Loading,
}

#[derive(Debug, Clone)]
pub enum MainViewMessage {
    DebuggingInformationLoaded(String),
    DialogClosed(ContentDialogResult),
    LegalDisclaimerClosed(ContentDialogResult),
    HelpMenuItemClicked(String),
    NavigationPaneBackRequested,
    NavigationPaneOpenChanged(bool),
    NavigationPaneTagChanged(Option<String>),
    NavigationPaneToggleRequested,
    ThemeChanged,
    UpdateChecked(Option<update::Info>),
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
    navigation_current_page: MainViewPage,
    navigation_page_history: Vec<MainViewPage>,
    navigation_pane_open: bool,
    show_legal_disclaimer: bool,
    update_info: Option<update::Info>,
}

impl MainView {
    fn check_for_updates(&mut self, context: &ComponentContext<Self>) {
        if self.checking_for_updates {
            return;
        }
        self.checking_for_updates = true;
        self.update_info = None;
        context.spawn_background(|_| match app::check_for_updates() {
            Ok(info) => MainViewMessage::UpdateChecked(info),
            Err(error) => MainViewMessage::UpdateError(error.to_string()),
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
                navigation_current_page: MainViewPage::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                show_legal_disclaimer: false,
                update_info: None,
            };
        }
        match config::update_options() {
            Ok(options) => {
                let mut this = Self {
                    checking_for_updates: false,
                    content_alignment: ContentAlignment::Right,
                    dialog: None,
                    navigation_current_page: MainViewPage::Home,
                    navigation_page_history: Vec::new(),
                    navigation_pane_open: true,
                    show_legal_disclaimer: false,
                    update_info: None,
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
                    this.check_for_updates(context);
                }
                this
            }
            Err(error) => Self {
                checking_for_updates: false,
                content_alignment: ContentAlignment::Right,
                dialog: Some(Dialog::Error(error.to_string())),
                navigation_current_page: MainViewPage::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                show_legal_disclaimer: false,
                update_info: None,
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
                "updates" => self.check_for_updates(context),
                _ => {}
            },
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
                self.update_info = info;
                self.checking_for_updates = false;
            }
            MainViewMessage::UpdateError(error) => {
                self.dialog = Some(Dialog::Error(error));
                self.checking_for_updates = false;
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
                    .left_header(if self.checking_for_updates {
                        ProgressRing::new()
                            .width(20.0)
                            .height(20.0)
                            .is_indeterminate(true)
                            .tooltip(translation::_g("Checking for updates..."))
                    } else {
                        View::from(Border::new())
                    })
                    .right_header(
                        Button::new()
                            .style(ButtonStyle::Subtle)
                            .width(40.0)
                            .height(44.0)
                            .margin(2.0)
                            .padding(0.0)
                            .content(FontIcon::new().glyph("\u{E897}").font_size(16.0))
                            .menu(Menu::new(
                                [
                                    MenuItem::item("updates", translation::_g("Check for Updates")),
                                    MenuItem::separator("separator-1"),
                                    MenuItem::item("github", translation::_g("GitHub Repository")),
                                    MenuItem::item("bug", translation::_g("Report a Bug")),
                                    MenuItem::item("discussions", translation::_g("Discussions")),
                                    MenuItem::separator("separator-2"),
                                    MenuItem::item("changelog", translation::_g("What's New?")),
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
                    .subtitle(translation::_g("Loading debugging information..."))
                    .on_closed(context.callback(MainViewMessage::DialogClosed))
                    .into(),
                None => ContentDialog::new(),
            })
    }
}

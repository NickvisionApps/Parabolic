use crate::views::{home_page::HomePage, settings_page::SettingsPage};
use parabolic_core::{
    app, config, deno, translation, update,
    window::{Theme, WindowGeometry},
    ytdlp,
};
use std::rc::Rc;
use windows::{Foundation::Uri, System::Launcher, core::HSTRING};
use windows_reactor::{
    Border, Button, ButtonStyle, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, EncodedImage, FontIcon, Grid, GridLength, Icon, Key,
    Menu, MenuExt, MenuItem, NavigationView, NavigationViewBackButtonVisible, NavigationViewItem,
    ProgressRing, ScrollBarVisibility, ScrollViewer, Symbol, SystemBackdrop, TextBlock,
    TextWrapping, TitleBar, TooltipExt, View, ViewContext, WindowPlacement, WindowTheme,
    WindowTitleBarHeight, WindowVisuals,
};

#[derive(Debug)]
pub enum Dialog {
    About,
    Changelog,
    Error(String),
}

#[derive(Debug, Clone)]
pub enum MainViewMessage {
    AppUpdateChecked(Option<update::Info>),
    DenoUpdateChecked(Option<update::Info>),
    DialogClosed(ContentDialogResult),
    HelpMenuItemClicked(String),
    NavigationPaneBackRequested,
    NavigationPaneOpenChanged(bool),
    NavigationPaneTagChanged(Option<String>),
    NavigationPaneToggleRequested,
    UpdateError(String),
    WindowPlacementChanged(WindowPlacement),
    YtdlpUpdateChecked(Option<update::Info>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
}

#[derive(Debug)]
pub struct MainView {
    app_update_info: Option<update::Info>,
    deno_update_info: Option<update::Info>,
    dialog: Option<Dialog>,
    navigation_current_page: Page,
    navigation_page_history: Vec<Page>,
    navigation_pane_open: bool,
    pending_update_checks: u8,
    ytdlp_update_info: Option<update::Info>,
}

impl MainView {
    fn check_for_updates(&mut self, context: &ComponentContext<Self>) {
        if self.pending_update_checks > 0 {
            return;
        }
        self.pending_update_checks = 3;
        context.spawn_background(|_| match app::check_for_updates() {
            Ok(info) => MainViewMessage::AppUpdateChecked(info),
            Err(error) => MainViewMessage::UpdateError(error.to_string()),
        });
        context.spawn_background(|_| match deno::check_for_updates() {
            Ok(info) => MainViewMessage::DenoUpdateChecked(info),
            Err(error) => MainViewMessage::UpdateError(error.to_string()),
        });
        context.spawn_background(|_| match ytdlp::check_for_updates() {
            Ok(info) => MainViewMessage::YtdlpUpdateChecked(info),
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
                app_update_info: None,
                deno_update_info: None,
                pending_update_checks: 0,
                dialog: Some(Dialog::Error(error.to_string())),
                navigation_current_page: Page::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                ytdlp_update_info: None,
            };
        }
        match config::update_options() {
            Ok(options) => {
                let mut this = Self {
                    app_update_info: None,
                    deno_update_info: None,
                    pending_update_checks: 0,
                    dialog: None,
                    navigation_current_page: Page::Home,
                    navigation_page_history: Vec::new(),
                    navigation_pane_open: true,
                    ytdlp_update_info: None,
                };
                if options.automatically_check_for_updates() {
                    this.check_for_updates(context);
                }
                this
            }
            Err(error) => Self {
                app_update_info: None,
                deno_update_info: None,
                pending_update_checks: 0,
                dialog: Some(Dialog::Error(error.to_string())),
                navigation_current_page: Page::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                ytdlp_update_info: None,
            },
        }
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            MainViewMessage::AppUpdateChecked(info) => {
                self.app_update_info = info;
                self.pending_update_checks = self.pending_update_checks.saturating_sub(1);
            }
            MainViewMessage::DenoUpdateChecked(info) => {
                self.deno_update_info = info;
                self.pending_update_checks = self.pending_update_checks.saturating_sub(1);
            }
            MainViewMessage::DialogClosed(_result) => self.dialog = None,
            MainViewMessage::HelpMenuItemClicked(key) => match key.as_str() {
                "about" => self.dialog = Some(Dialog::About),
                "changelog" => self.dialog = Some(Dialog::Changelog),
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
                    Some("home") => Page::Home,
                    Some("settings") => Page::Settings,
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
            MainViewMessage::UpdateError(error) => {
                self.dialog = Some(Dialog::Error(error));
                self.pending_update_checks = self.pending_update_checks.saturating_sub(1);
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
            MainViewMessage::YtdlpUpdateChecked(info) => {
                self.ytdlp_update_info = info;
                self.pending_update_checks = self.pending_update_checks.saturating_sub(1);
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
                    .left_header(if self.pending_update_checks > 0 {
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
                        .is_selected(self.navigation_current_page == Page::Home),))
                    .footer_menu_items((NavigationViewItem::new()
                        .tag("settings")
                        .content(translation::_g("Settings"))
                        .icon(Symbol::Setting)
                        .is_selected(self.navigation_current_page == Page::Settings),))
                    .content(match self.navigation_current_page {
                        Page::Home => View::component::<HomePage>(()),
                        Page::Settings => View::component::<SettingsPage>(()),
                    })
                    .on_is_pane_open_changed(
                        context.callback(MainViewMessage::NavigationPaneOpenChanged),
                    )
                    .on_selected_tag_changed(context.callback(|tag: Option<Rc<str>>| {
                        MainViewMessage::NavigationPaneTagChanged(tag.map(|t| t.to_string()))
                    })),
            ))
            .content_dialog(match &self.dialog {
                Some(Dialog::About) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_p("AppName", "About Parabolic"))
                    .content("TODO")
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(Dialog::Changelog) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("What's New?"))
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                TextBlock::new()
                                    .text(app::CHANGELOG)
                                    .text_wrapping(TextWrapping::Wrap),
                            ),
                    )
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                Some(Dialog::Error(error)) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("Error"))
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                TextBlock::new()
                                    .text(error)
                                    .text_wrapping(TextWrapping::Wrap),
                            ),
                    )
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::DialogClosed)),
                None => ContentDialog::new(),
            })
    }
}

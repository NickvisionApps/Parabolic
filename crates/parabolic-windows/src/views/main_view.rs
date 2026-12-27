use std::rc::Rc;

use parabolic_core::{
    app, config, deno, translation, update,
    window::{Theme, WindowGeometry},
    ytdlp,
};
use windows_reactor::{
    Component, ComponentContext, ContentDialog, ContentDialogButton, ContentDialogExt,
    ContentDialogResult, EncodedImage, Grid, GridLength, Icon, NavigationView,
    NavigationViewBackButtonVisible, NavigationViewItem, Symbol, SystemBackdrop, TitleBar, View,
    ViewContext, WindowPlacement, WindowTheme, WindowVisuals,
};

use crate::views::{home_page::HomePage, settings_page::SettingsPage};

#[derive(Debug, Clone)]
pub enum MainViewMessage {
    AppUpdateChecked(Option<update::Info>),
    DenoUpdateChecked(Option<update::Info>),
    Error(String),
    ErrorClosed(ContentDialogResult),
    NavigationPaneBackRequested,
    NavigationPaneOpenChanged(bool),
    NavigationPaneTagChanged(Option<String>),
    NavigationPaneToggleRequested,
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
    error: Option<String>,
    navigation_current_page: Page,
    navigation_page_history: Vec<Page>,
    navigation_pane_open: bool,
    ytdlp_update_info: Option<update::Info>,
}

impl Component for MainView {
    type Input = ();
    type Message = MainViewMessage;

    fn create(_input: &Self::Input, context: &ComponentContext<Self>) -> Self {
        if let Err(error) = translation::use_user_language() {
            return Self {
                app_update_info: None,
                deno_update_info: None,
                error: Some(error.to_string()),
                navigation_current_page: Page::Home,
                navigation_page_history: Vec::new(),
                navigation_pane_open: true,
                ytdlp_update_info: None,
            };
        }
        match config::update_options() {
            Ok(options) => {
                if options.automatically_check_for_updates() {
                    context.spawn_background(|_| match app::check_for_updates() {
                        Ok(info) => MainViewMessage::AppUpdateChecked(info),
                        Err(error) => MainViewMessage::Error(error.to_string()),
                    });
                    context.spawn_background(|_| match deno::check_for_updates() {
                        Ok(info) => MainViewMessage::DenoUpdateChecked(info),
                        Err(error) => MainViewMessage::Error(error.to_string()),
                    });
                    context.spawn_background(|_| match ytdlp::check_for_updates() {
                        Ok(info) => MainViewMessage::YtdlpUpdateChecked(info),
                        Err(error) => MainViewMessage::Error(error.to_string()),
                    });
                }
            }
            Err(error) => {
                return Self {
                    app_update_info: None,
                    deno_update_info: None,
                    error: Some(error.to_string()),
                    navigation_current_page: Page::Home,
                    navigation_page_history: Vec::new(),
                    navigation_pane_open: true,
                    ytdlp_update_info: None,
                };
            }
        }
        Self {
            app_update_info: None,
            deno_update_info: None,
            error: None,
            navigation_current_page: Page::Home,
            navigation_page_history: Vec::new(),
            navigation_pane_open: true,
            ytdlp_update_info: None,
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            MainViewMessage::AppUpdateChecked(info) => self.app_update_info = info,
            MainViewMessage::DenoUpdateChecked(info) => self.deno_update_info = info,
            MainViewMessage::Error(error) => self.error = error.is_empty().then_some(error),
            MainViewMessage::ErrorClosed(_) => self.error = None,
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
                        self.error = Some(error.to_string());
                    }
                }
                Err(error) => self.error = Some(error.to_string()),
            },
            MainViewMessage::YtdlpUpdateChecked(info) => self.ytdlp_update_info = info,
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
            .content_dialog(
                ContentDialog::new()
                    .is_open(self.error.is_some())
                    .title(translation::_g("Error"))
                    .content(self.error.clone().unwrap_or_default())
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(MainViewMessage::ErrorClosed)),
            )
    }
}

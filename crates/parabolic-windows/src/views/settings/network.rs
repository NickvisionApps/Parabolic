use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard},
};
use parabolic_core::{config, cookies, network, translation};
use std::{path::PathBuf, rc::Rc};
use strum::VariantArray;
use windows_pickers::OpenFilePicker;
use windows_reactor::{
    Button, ComboBox, Component, ComponentContext, ContentDialogExt, FontIcon, FontWeight, Grid,
    GridLength, HorizontalAlignment, Orientation, ScrollBarVisibility, ScrollViewer, StackPanel,
    TextBlock, TextBox, TextTrimming, TextWrapping, Thickness, TooltipExt, VerticalAlignment, View,
    ViewContext,
};

#[derive(Debug, Clone)]
pub enum NetworkViewMessage {
    CookiesBrowserSelected(Option<usize>),
    CookiesFileBrowseRequested,
    CookiesFileChosen(Option<PathBuf>),
    CookiesFileCleared,
    CookiesFileFailed(String),
    DialogClosed,
    ProxyUrlChanged(Rc<str>),
}

#[derive(Debug)]
pub struct NetworkView {
    error: Option<String>,
}

impl Component for NetworkView {
    type Input = ContentAlignment;
    type Message = NetworkViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::network_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            NetworkViewMessage::CookiesFileBrowseRequested => {
                let _ = OpenFilePicker::new()
                    .title(translation::_g("Cookies File"))
                    .filter_extensions("TXT", ["txt"])
                    .request(context, |result| match result {
                        Ok(path) => NetworkViewMessage::CookiesFileChosen(path),
                        Err(error) => NetworkViewMessage::CookiesFileFailed(error.to_string()),
                    });
            }
            NetworkViewMessage::CookiesFileFailed(error) => self.error = Some(error),
            message => {
                self.error = config::network_options()
                    .and_then(|mut options| {
                        match message {
                            NetworkViewMessage::CookiesBrowserSelected(index) => {
                                match index.and_then(|index| cookies::Browser::VARIANTS.get(index))
                                {
                                    Some(browser) => options.set_cookies_browser(*browser),
                                    None => return Ok(()),
                                }
                            }
                            NetworkViewMessage::CookiesFileChosen(Some(path)) => {
                                options.set_cookies_path(path)
                            }
                            NetworkViewMessage::CookiesFileCleared => {
                                options.set_cookies_path(PathBuf::new())
                            }
                            NetworkViewMessage::ProxyUrlChanged(url) => {
                                options.set_proxy_url(url.to_string())
                            }
                            _ => return Ok(()),
                        }
                        config::set_network_options(options)
                    })
                    .err()
                    .map(|error| error.to_string());
            }
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::network_options().unwrap_or_default();
        View::from(
            Grid::new().rows([GridLength::Auto, GridLength::STAR]).children((
                StackPanel::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .max_width(1000.0)
                    .children((TextBlock::new()
                        .text(translation::_g("Network"))
                        .font_size(28.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .text_wrapping(TextWrapping::Wrap),)),
                ScrollViewer::new()
                    .grid_row(1)
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        Grid::new().children((StackPanel::new()
                            .spacing(4.0)
                            .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                            .max_width(1000.0)
                            .children((
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Cookies from Browser"))
                                        .description(translation::_g("Use your sign-ins from this browser to reach private or age-restricted media."))
                                        .content_alignment(*alignment)
                                        .content(
                                            ComboBox::new()
                                                .width(200.0)
                                                .horizontal_alignment(HorizontalAlignment::Left)
                                                .automation_name(translation::_g("Cookies from Browser"))
                                                .items_source(
                                                    cookies::Browser::VARIANTS.iter().map(ToString::to_string),
                                                )
                                                .selected_index(
                                                    cookies::Browser::VARIANTS
                                                        .iter()
                                                        .position(|value| *value == options.cookies_browser())
                                                        .unwrap_or_default(),
                                                )
                                                .on_selection_changed(
                                                    context.callback(NetworkViewMessage::CookiesBrowserSelected),
                                                ),
                                        ),
                                ),
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Cookies File"))
                                        .description(translation::_g("Use sign-ins from a cookies.txt file. Ignored when a browser is chosen."))
                                        .content_alignment(*alignment)
                                        .content(
                                            StackPanel::new()
                                                .orientation(Orientation::Horizontal)
                                                .spacing(8.0)
                                                .children((
                                                    TextBlock::new()
                                                        .text(
                                                            options
                                                                .cookies_path()
                                                                .file_name()
                                                                .filter(|_| options.cookies_path().is_file())
                                                                .map_or_else(
                                                                    || translation::_g("No file selected"),
                                                                    |name| name.to_string_lossy().into_owned(),
                                                                ),
                                                        )
                                                        .max_width(100.0)
                                                        .text_trimming(TextTrimming::CharacterEllipsis)
                                                        .vertical_alignment(VerticalAlignment::Center),
                                                    Button::new()
                                                        .automation_name(translation::_g("Browse"))
                                                        .content(FontIcon::new().glyph("\u{E8E5}").font_size(16.0))
                                                        .on_click(
                                                            context.message(
                                                                NetworkViewMessage::CookiesFileBrowseRequested,
                                                            ),
                                                        )
                                                        .tooltip(translation::_g("Browse")),
                                                    Button::new()
                                                        .automation_name(translation::_g("Clear"))
                                                        .is_enabled(options.cookies_path().is_file())
                                                        .content(FontIcon::new().glyph("\u{E894}").font_size(16.0))
                                                        .on_click(
                                                            context.message(NetworkViewMessage::CookiesFileCleared),
                                                        )
                                                        .tooltip(translation::_g("Clear")),
                                                )),
                                        ),
                                ),
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Proxy URL"))
                                        .description(translation::_g("Connect to sites through this proxy server."))
                                        .content_alignment(*alignment)
                                        .content(
                                            TextBox::new()
                                                .width(200.0)
                                                .horizontal_alignment(HorizontalAlignment::Left)
                                                .automation_name(translation::_g("Proxy URL"))
                                                .placeholder_text(network::system_proxy_url().unwrap_or_default())
                                                .text(options.proxy_url())
                                                .on_text_changed(context.callback(NetworkViewMessage::ProxyUrlChanged)),
                                        ),
                                ),
                            )),)),
                    ),
            )),
        )
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| NetworkViewMessage::DialogClosed),
        ))
    }
}

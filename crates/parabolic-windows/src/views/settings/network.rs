use crate::{
    controls::{
        error::ErrorDialog,
        settings::{ContentAlignment, SettingsCard, SettingsLayout},
    },
    helpers::traits::ComboBoxExt,
};
use parabolic_core::{config, network, translation};
use std::{path::PathBuf, rc::Rc};
use windows_pickers::OpenFilePicker;
use windows_reactor::{
    Button, ComboBox, Component, ComponentContext, ContentDialogExt, FontIcon, HorizontalAlignment,
    Orientation, StackPanel, TextBlock, TextBox, TextTrimming, TooltipExt, VerticalAlignment, View,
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

impl NetworkView {
    fn choose_cookies_file(&mut self, context: &ComponentContext<Self>) {
        let _ = OpenFilePicker::new()
            .title(translation::_g("Cookies File"))
            .filter_extensions("TXT", ["txt"])
            .request(context, |result| match result {
                Ok(path) => NetworkViewMessage::CookiesFileChosen(path),
                Err(error) => NetworkViewMessage::CookiesFileFailed(error.to_string()),
            });
    }

    fn clear_cookies_file(&mut self) {
        self.error = config::network_options()
            .and_then(|mut options| {
                options.set_cookies_path(PathBuf::new());
                config::set_network_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_cookies_browser_selected(&mut self, index: Option<usize>) {
        if let Some(browser) = ComboBox::selected_variant(index) {
            self.error = config::network_options()
                .and_then(|mut options| {
                    options.set_cookies_browser(browser);
                    config::set_network_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_cookies_file_chosen(&mut self, path: Option<PathBuf>) {
        if let Some(path) = path {
            self.error = config::network_options()
                .and_then(|mut options| {
                    options.set_cookies_path(path);
                    config::set_network_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_cookies_file_failed(&mut self, error: String) {
        self.error = Some(error);
    }

    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_proxy_url_changed(&mut self, url: Rc<str>) {
        self.error = config::network_options()
            .and_then(|mut options| {
                options.set_proxy_url(url.to_string());
                config::set_network_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }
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
            NetworkViewMessage::CookiesBrowserSelected(index) => {
                self.on_cookies_browser_selected(index)
            }
            NetworkViewMessage::CookiesFileBrowseRequested => self.choose_cookies_file(context),
            NetworkViewMessage::CookiesFileChosen(path) => self.on_cookies_file_chosen(path),
            NetworkViewMessage::CookiesFileCleared => self.clear_cookies_file(),
            NetworkViewMessage::CookiesFileFailed(error) => self.on_cookies_file_failed(error),
            NetworkViewMessage::DialogClosed => self.on_dialog_closed(),
            NetworkViewMessage::ProxyUrlChanged(url) => self.on_proxy_url_changed(url),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::network_options().unwrap_or_default();
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Network"))
                .cards([
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Cookies from Browser"))
                            .description(translation::_g(
                                "Use your sign-ins from this browser to reach private or age-restricted media.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                ComboBox::new()
                                    .automation_name(translation::_g("Cookies from Browser"))
                                    .width(200.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .variants(options.cookies_browser())
                                    .on_selection_changed(
                                        context
                                            .callback(NetworkViewMessage::CookiesBrowserSelected),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Cookies File"))
                            .description(translation::_g(
                                "Use sign-ins from a cookies.txt file. Ignored when a browser is chosen.",
                            ))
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
                                            .content(
                                                FontIcon::new().glyph("\u{E8E5}").font_size(16.0),
                                            )
                                            .on_click(context.message(
                                                NetworkViewMessage::CookiesFileBrowseRequested,
                                            ))
                                            .tooltip(translation::_g("Browse")),
                                        Button::new()
                                            .automation_name(translation::_g("Clear"))
                                            .is_enabled(options.cookies_path().is_file())
                                            .content(
                                                FontIcon::new().glyph("\u{E894}").font_size(16.0),
                                            )
                                            .on_click(
                                                context.message(
                                                    NetworkViewMessage::CookiesFileCleared,
                                                ),
                                            )
                                            .tooltip(translation::_g("Clear")),
                                    )),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Proxy URL"))
                            .description(translation::_g(
                                "Connect to sites through this proxy server.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                TextBox::new()
                                    .width(200.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .automation_name(translation::_g("Proxy URL"))
                                    .placeholder_text(
                                        network::system_proxy_url().unwrap_or_default(),
                                    )
                                    .text(options.proxy_url())
                                    .on_text_changed(
                                        context.callback(NetworkViewMessage::ProxyUrlChanged),
                                    ),
                            ),
                    ),
                ]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| NetworkViewMessage::DialogClosed))
                .view(),
        )
    }
}

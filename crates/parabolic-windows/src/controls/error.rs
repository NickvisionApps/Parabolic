use crate::controls::loading::LoadingDialog;
use parabolic_core::{debug, error::Report, translation};
use windows::{
    ApplicationModel::DataTransfer::{Clipboard, DataPackage},
    Foundation::Uri,
    System::Launcher,
    core::HSTRING,
};
use windows_reactor::{
    Border, Callback, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, Expander, HorizontalAlignment, IntoPayloadCallback,
    ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextWrapping, Thickness, View,
    ViewContext,
};

#[derive(Debug)]
enum ErrorDialogHostMessage {
    Closed(ContentDialogResult),
    DebuggingInformationLoaded(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ErrorDialog {
    on_closed: Option<Callback<ContentDialogResult>>,
    report: Option<Report>,
}

#[derive(Debug, Default)]
struct ErrorDialogHost {
    gathering: bool,
}

impl ErrorDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn closed(&self) -> Option<&Callback<ContentDialogResult>> {
        self.on_closed.as_ref()
    }

    pub fn error<'a, E: ?Sized>(mut self, error: Option<&'a E>) -> Self
    where
        Report: From<&'a E>,
    {
        self.report = error.map(Report::from);
        self
    }

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
        self
    }

    pub const fn report(&self) -> Option<&Report> {
        self.report.as_ref()
    }

    pub fn view(self) -> View {
        View::component::<ErrorDialogHost>(self)
    }
}

impl ErrorDialogHost {
    fn on_dialog_closed(&mut self, result: ContentDialogResult, context: &ComponentContext<Self>) {
        if self.gathering {
            return;
        }
        if result == ContentDialogResult::Primary {
            self.gathering = true;
            context.spawn_background(|_| {
                ErrorDialogHostMessage::DebuggingInformationLoaded(debug::report())
            });
            return;
        }
        if let Some(callback) = context.input().closed() {
            callback.call(ContentDialogResult::None);
        }
    }

    fn on_debugging_information_loaded(
        &mut self,
        information: &str,
        context: &ComponentContext<Self>,
    ) {
        self.gathering = false;
        if let Some(report) = context.input().report() {
            let issue = report.issue(information);
            if let Some(text) = issue.clipboard() {
                DataPackage::new()
                    .and_then(|package| {
                        package.SetText(&HSTRING::from(text))?;
                        Clipboard::SetContent(&package)?;
                        Clipboard::Flush()
                    })
                    .ok();
            }
            if let Ok(uri) = Uri::CreateUri(&HSTRING::from(issue.url())) {
                Launcher::LaunchUriAsync(&uri).ok();
            }
        }
        if let Some(callback) = context.input().closed() {
            callback.call(ContentDialogResult::None);
        }
    }
}

impl Component for ErrorDialogHost {
    type Input = ErrorDialog;
    type Message = ErrorDialogHostMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self::default()
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            ErrorDialogHostMessage::Closed(result) => self.on_dialog_closed(result, context),
            ErrorDialogHostMessage::DebuggingInformationLoaded(information) => {
                self.on_debugging_information_loaded(&information, context);
            }
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let dialog = input.report().map_or_else(ContentDialog::new, |report| {
            if self.gathering {
                LoadingDialog::new()
                    .title(translation::_g("Loading Debugging Information"))
                    .description(translation::_g("Scanning your environment\u{2026}"))
                    .on_closed(context.callback(ErrorDialogHostMessage::Closed))
                    .into()
            } else {
                let mut dialog = ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("Error"))
                    .content(
                        ScrollViewer::new()
                            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                            .content(
                                StackPanel::new()
                                    .spacing(12.0)
                                    .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                                    .children((
                                        TextBlock::new()
                                            .text(translation::_f(
                                                "{0} (Code: {1})",
                                                &[&report.description(), &report.code()],
                                            ))
                                            .text_wrapping(TextWrapping::Wrap),
                                        Expander::new()
                                            .horizontal_alignment(HorizontalAlignment::Stretch)
                                            .horizontal_content_alignment(
                                                HorizontalAlignment::Stretch,
                                            )
                                            .header(
                                                TextBlock::new()
                                                    .text(translation::_g("View Details")),
                                            )
                                            .content(
                                                TextBlock::new()
                                                    .text(report.details())
                                                    .is_text_selection_enabled(true)
                                                    .text_wrapping(TextWrapping::Wrap),
                                            ),
                                    )),
                            ),
                    )
                    .close_button_text(translation::_g("OK"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(ErrorDialogHostMessage::Closed));
                if report.is_reportable() {
                    dialog = dialog.primary_button_text(translation::_g("Report a Bug"));
                }
                dialog
            }
        });
        Border::new().width(0.0).height(0.0).content_dialog(dialog)
    }
}

impl From<ErrorDialog> for View {
    fn from(dialog: ErrorDialog) -> Self {
        dialog.view()
    }
}

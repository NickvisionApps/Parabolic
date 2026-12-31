use parabolic_core::translation;
use std::fmt::Display;
use windows_reactor::{
    Callback, ContentDialog, ContentDialogButton, ContentDialogResult, IntoPayloadCallback,
    ScrollBarVisibility, ScrollViewer, TextBlock, TextWrapping, Thickness,
};

#[derive(Debug, Default)]
pub struct ErrorDialog {
    error: Option<String>,
    on_closed: Option<Callback<ContentDialogResult>>,
}

impl ErrorDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error<E: Display>(mut self, error: Option<&E>) -> Self {
        self.error = error.map(ToString::to_string);
        self
    }

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
        self
    }

    pub fn view(self) -> ContentDialog {
        let Some(error) = self.error else {
            return ContentDialog::new();
        };
        let dialog = ContentDialog::new()
            .is_open(true)
            .title(translation::_g("Error"))
            .content(
                ScrollViewer::new()
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        TextBlock::new()
                            .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                            .text(error)
                            .text_wrapping(TextWrapping::Wrap),
                    ),
            )
            .close_button_text(translation::_g("OK"))
            .default_button(ContentDialogButton::Close);
        if let Some(callback) = self.on_closed {
            dialog.on_closed(callback)
        } else {
            dialog
        }
    }
}

impl From<ErrorDialog> for ContentDialog {
    fn from(dialog: ErrorDialog) -> Self {
        dialog.view()
    }
}

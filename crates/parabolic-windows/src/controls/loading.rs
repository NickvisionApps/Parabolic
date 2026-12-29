use parabolic_core::translation;
use windows_reactor::{
    Callback, ContentDialog, ContentDialogResult, HorizontalAlignment, IntoPayloadCallback,
    ProgressRing, StackPanel, TextAlignment, TextBlock, TextWrapping, VerticalAlignment,
};

#[derive(Debug, Default)]
pub struct LoadingDialog {
    on_closed: Option<Callback<ContentDialogResult>>,
    subtitle: String,
}

impl LoadingDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn view(self) -> ContentDialog {
        let dialog = ContentDialog::new()
            .is_open(true)
            .title(translation::_g("Please Wait"))
            .content(
                StackPanel::new().spacing(12.0).children((
                    ProgressRing::new()
                        .width(32.0)
                        .height(32.0)
                        .margin(12.0)
                        .horizontal_alignment(HorizontalAlignment::Center)
                        .vertical_alignment(VerticalAlignment::Center)
                        .is_indeterminate(true),
                    TextBlock::new()
                        .text(self.subtitle)
                        .text_wrapping(TextWrapping::Wrap)
                        .text_alignment(TextAlignment::Center)
                        .horizontal_alignment(HorizontalAlignment::Center)
                        .opacity(0.7),
                )),
            );
        if let Some(callback) = self.on_closed {
            dialog.on_closed(callback)
        } else {
            dialog
        }
    }
}

impl From<LoadingDialog> for ContentDialog {
    fn from(dialog: LoadingDialog) -> Self {
        dialog.view()
    }
}

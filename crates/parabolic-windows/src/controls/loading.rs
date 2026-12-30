use crate::controls::header::DialogHeader;
use parabolic_core::translation;
use windows_reactor::{
    Callback, ContentDialog, ContentDialogResult, HorizontalAlignment, IntoPayloadCallback,
    ProgressBar, ProgressRing, StackPanel, VerticalAlignment, View,
};

#[derive(Debug, Default)]
pub struct LoadingDialog {
    cancellable: bool,
    glyph: String,
    on_closed: Option<Callback<ContentDialogResult>>,
    progress: Option<u64>,
    subtitle: String,
    title: String,
}

impl LoadingDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancellable(mut self, cancellable: bool) -> Self {
        self.cancellable = cancellable;
        self
    }

    pub fn glyph(mut self, glyph: impl Into<String>) -> Self {
        self.glyph = glyph.into();
        self
    }

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
        self
    }

    pub fn progress(mut self, progress: u64) -> Self {
        self.progress = Some(progress);
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn view(self) -> ContentDialog {
        let mut dialog = ContentDialog::new().is_open(true).content(
            StackPanel::new().spacing(12.0).children((
                DialogHeader::new()
                    .glyph(self.glyph)
                    .title(self.title)
                    .description(self.subtitle),
                if let Some(progress) = self.progress.filter(|progress| *progress > 0) {
                    View::from(
                        ProgressBar::new()
                            .width(300.0)
                            .margin(12.0)
                            .maximum(100.0)
                            .value(progress as f64),
                    )
                } else {
                    View::from(
                        ProgressRing::new()
                            .width(32.0)
                            .height(32.0)
                            .margin(12.0)
                            .horizontal_alignment(HorizontalAlignment::Center)
                            .vertical_alignment(VerticalAlignment::Center)
                            .is_indeterminate(true),
                    )
                },
            )),
        );
        if self.cancellable {
            dialog = dialog.close_button_text(translation::_g("Cancel"));
        }
        if let Some(callback) = self.on_closed {
            dialog = dialog.on_closed(callback);
        }
        dialog
    }
}

impl From<LoadingDialog> for ContentDialog {
    fn from(dialog: LoadingDialog) -> Self {
        dialog.view()
    }
}

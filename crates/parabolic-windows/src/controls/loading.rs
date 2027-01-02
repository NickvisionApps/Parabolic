use num_traits::ToPrimitive;
use parabolic_core::translation;
use windows_reactor::{
    Callback, ContentDialog, ContentDialogResult, HorizontalAlignment, IntoPayloadCallback,
    ProgressBar, ProgressRing, StackPanel, TextBlock, TextWrapping, Thickness, VerticalAlignment,
    View,
};

#[derive(Debug, Default)]
pub struct LoadingDialog {
    cancellable: bool,
    description: String,
    on_closed: Option<Callback<ContentDialogResult>>,
    progress: u64,
    title: String,
}

impl LoadingDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn cancellable(mut self, cancellable: bool) -> Self {
        self.cancellable = cancellable;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
        self
    }

    pub const fn progress(mut self, progress: u64) -> Self {
        self.progress = progress;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn view(self) -> ContentDialog {
        let mut children = Vec::<View>::new();
        if !self.description.is_empty() {
            children.push(
                TextBlock::new()
                    .text(self.description)
                    .text_wrapping(TextWrapping::Wrap)
                    .opacity(0.7)
                    .into(),
            );
        }
        if self.progress > 0 {
            children.push(
                ProgressBar::new()
                    .margin(Thickness::xy(0.0, 12.0))
                    .horizontal_alignment(HorizontalAlignment::Stretch)
                    .maximum(100.0)
                    .value(self.progress.to_f64().unwrap_or_default())
                    .into(),
            );
        } else {
            children.push(
                ProgressRing::new()
                    .width(32.0)
                    .height(32.0)
                    .margin(Thickness::xy(0.0, 12.0))
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .vertical_alignment(VerticalAlignment::Center)
                    .is_indeterminate(true)
                    .into(),
            );
        }
        let mut dialog = ContentDialog::new()
            .is_open(true)
            .title(self.title)
            .content(StackPanel::new().spacing(12.0).children(children));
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

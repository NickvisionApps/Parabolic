use parabolic_core::translation;
use windows_reactor::{
    Callback, ContentDialog, ContentDialogButton, ContentDialogResult, ScrollBarVisibility,
    ScrollViewer, TextBlock, TextWrapping,
};

pub fn dialog(error: Option<&str>, on_closed: Callback<ContentDialogResult>) -> ContentDialog {
    match error {
        Some(error) => ContentDialog::new()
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
            .on_closed(on_closed),
        None => ContentDialog::new(),
    }
}

use windows_reactor::{
    Border, FontIcon, FontWeight, HorizontalAlignment, StackPanel, TextAlignment, TextBlock,
    TextWrapping, View,
};

#[derive(Debug, Default)]
pub struct DialogHeader {
    description: String,
    glyph: String,
    title: String,
}

impl DialogHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn glyph(mut self, glyph: impl Into<String>) -> Self {
        self.glyph = glyph.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn view(self) -> View {
        StackPanel::new()
            .spacing(8.0)
            .children((
                FontIcon::new()
                    .glyph(self.glyph)
                    .font_size(40.0)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .opacity(0.7),
                TextBlock::new()
                    .text(self.title)
                    .font_size(20.0)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .text_wrapping(TextWrapping::Wrap)
                    .text_alignment(TextAlignment::Center)
                    .horizontal_alignment(HorizontalAlignment::Center),
                if self.description.is_empty() {
                    View::from(Border::new())
                } else {
                    View::from(
                        TextBlock::new()
                            .text(self.description)
                            .text_wrapping(TextWrapping::Wrap)
                            .text_alignment(TextAlignment::Center)
                            .horizontal_alignment(HorizontalAlignment::Center)
                            .opacity(0.7),
                    )
                },
            ))
            .into()
    }
}

impl From<DialogHeader> for View {
    fn from(header: DialogHeader) -> Self {
        header.view()
    }
}

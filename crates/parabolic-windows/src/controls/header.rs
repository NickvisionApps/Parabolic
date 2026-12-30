use windows_reactor::{
    Border, FontIcon, FontWeight, Grid, GridLength, StackPanel, TextBlock, TextWrapping,
    VerticalAlignment, View,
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
            .spacing(12.0)
            .children((
                Grid::new()
                    .columns([GridLength::Auto, GridLength::STAR])
                    .column_spacing(12.0)
                    .children((
                        FontIcon::new()
                            .grid_column(0)
                            .glyph(self.glyph)
                            .font_size(20.0)
                            .vertical_alignment(VerticalAlignment::Center),
                        TextBlock::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .text(self.title)
                            .font_size(20.0)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .text_wrapping(TextWrapping::Wrap)
                            .max_lines(2),
                    )),
                if self.description.is_empty() {
                    View::from(Border::new())
                } else {
                    View::from(
                        TextBlock::new()
                            .text(self.description)
                            .text_wrapping(TextWrapping::Wrap)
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

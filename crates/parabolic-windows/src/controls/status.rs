use windows_reactor::{
    Border, FontIcon, FontWeight, HorizontalAlignment, StackPanel, TextAlignment, TextBlock,
    TextWrapping, Thickness, VerticalAlignment, View,
};

#[derive(Debug, Default)]
pub struct StatusPage {
    content: Option<View>,
    icon: String,
    subtitle: String,
    title: String,
}

impl StatusPage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn content(mut self, content: impl Into<View>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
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

    pub fn view(self) -> View {
        let mut children = Vec::new();
        if !self.icon.is_empty() {
            children.push(View::from(
                FontIcon::new()
                    .glyph(self.icon)
                    .font_size(48.0)
                    .horizontal_alignment(HorizontalAlignment::Center),
            ));
        }
        children.push(View::from(
            TextBlock::new()
                .text(self.title)
                .font_size(20.0)
                .font_weight(FontWeight::SEMI_BOLD)
                .text_alignment(TextAlignment::Center)
                .text_wrapping(TextWrapping::Wrap),
        ));
        if !self.subtitle.is_empty() {
            children.push(View::from(
                TextBlock::new()
                    .text(self.subtitle)
                    .opacity(0.7)
                    .text_alignment(TextAlignment::Center)
                    .text_wrapping(TextWrapping::Wrap),
            ));
        }
        if let Some(content) = self.content {
            children.push(View::from(
                Border::new()
                    .margin(Thickness::new(0.0, 8.0, 0.0, 0.0))
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .content(content),
            ));
        }
        StackPanel::new()
            .spacing(8.0)
            .margin(Thickness::uniform(24.0))
            .horizontal_alignment(HorizontalAlignment::Center)
            .vertical_alignment(VerticalAlignment::Center)
            .children(children)
            .into()
    }
}

impl From<StatusPage> for View {
    fn from(page: StatusPage) -> Self {
        page.view()
    }
}

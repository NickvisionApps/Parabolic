use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use windows_reactor::{
    Grid, GridLength, RichText, RichTextBlock, RichTextHyperlink, RichTextInline, RichTextRun,
    StackPanel, TextBlock, TextWrapping, Thickness, View,
};

#[derive(Debug, Default)]
pub struct MarkdownLabel {
    margin: Option<Thickness>,
    text: String,
}

impl MarkdownLabel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn margin(mut self, margin: impl Into<Thickness>) -> Self {
        self.margin = Some(margin.into());
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn view(self) -> View {
        let mut blocks = Vec::<View>::new();
        let mut bold = 0;
        let mut font_size = 14.0;
        let mut inlines = Vec::new();
        let mut italic = 0;
        let mut link = None;
        let mut lists = Vec::new();
        let mut marker = None;
        for event in Parser::new_ext(&self.text, Options::ENABLE_STRIKETHROUGH) {
            if matches!(
                event,
                Event::Start(
                    Tag::CodeBlock(_)
                        | Tag::Heading { .. }
                        | Tag::Item
                        | Tag::List(_)
                        | Tag::Paragraph
                ) | Event::End(
                    TagEnd::CodeBlock
                        | TagEnd::Heading(_)
                        | TagEnd::Item
                        | TagEnd::List(_)
                        | TagEnd::Paragraph
                )
            ) && !inlines.is_empty()
            {
                let indent = 20.0 * lists.len() as f64;
                blocks.push(
                    Grid::new()
                        .columns([GridLength::Pixel(indent), GridLength::STAR])
                        .margin(Thickness::new(
                            0.0,
                            if font_size > 14.0 && !blocks.is_empty() {
                                12.0
                            } else {
                                0.0
                            },
                            0.0,
                            0.0,
                        ))
                        .children((
                            TextBlock::new()
                                .grid_column(0)
                                .margin(Thickness::new((indent - 20.0).max(0.0), 0.0, 0.0, 0.0))
                                .text(marker.take().unwrap_or_default()),
                            RichTextBlock::new()
                                .grid_column(1)
                                .font_size(font_size)
                                .text_wrapping(TextWrapping::Wrap)
                                .paragraphs(RichText::single_paragraph(std::mem::take(
                                    &mut inlines,
                                ))),
                        ))
                        .into(),
                );
            }
            match event {
                Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => {
                    inlines.push(RichTextInline::Run(RichTextRun {
                        text: text.into_string(),
                        is_bold: bold > 0,
                        is_italic: italic > 0,
                    }))
                }
                Event::End(TagEnd::Emphasis) => italic -= 1,
                Event::End(TagEnd::Heading(_)) => {
                    bold -= 1;
                    font_size = 14.0;
                }
                Event::End(TagEnd::Link) => link = None,
                Event::End(TagEnd::List(_)) => {
                    lists.pop();
                }
                Event::End(TagEnd::Strong) => bold -= 1,
                Event::HardBreak => inlines.push(RichTextInline::LineBreak),
                Event::SoftBreak => inlines.push(RichTextInline::Run(RichTextRun::plain(" "))),
                Event::Start(Tag::Emphasis) => italic += 1,
                Event::Start(Tag::Heading { level, .. }) => {
                    bold += 1;
                    font_size = match level as u8 {
                        1 => 20.0,
                        2 => 17.0,
                        _ => 15.0,
                    };
                }
                Event::Start(Tag::Item) => {
                    if let Some(number) = lists.last_mut() {
                        marker = Some(match number {
                            Some(number) => {
                                *number += 1;
                                format!("{}.", *number - 1)
                            }
                            None => "•".to_owned(),
                        });
                    }
                }
                Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.into_string()),
                Event::Start(Tag::List(start)) => lists.push(start),
                Event::Start(Tag::Strong) => bold += 1,
                Event::Text(text) => inlines.push(if let Some(uri) = &link {
                    RichTextInline::Hyperlink(RichTextHyperlink {
                        text: text.into_string(),
                        uri: uri.clone(),
                    })
                } else {
                    RichTextInline::Run(RichTextRun {
                        text: text.into_string(),
                        is_bold: bold > 0,
                        is_italic: italic > 0,
                    })
                }),
                _ => {}
            }
        }
        StackPanel::new()
            .margin(self.margin.unwrap_or_else(|| Thickness::uniform(0.0)))
            .spacing(4.0)
            .children(blocks)
            .into()
    }
}

impl From<MarkdownLabel> for View {
    fn from(label: MarkdownLabel) -> Self {
        label.view()
    }
}

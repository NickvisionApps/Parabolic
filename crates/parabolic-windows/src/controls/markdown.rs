use num_traits::ToPrimitive;
use pulldown_cmark::{CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};
use std::mem;
use windows::{Foundation::Uri, core::HSTRING};
use windows_reactor::{
    Callback, ContentDialog, ContentDialogButton, ContentDialogResult, Grid, GridLength,
    IntoPayloadCallback, RichText, RichTextBlock, RichTextHyperlink, RichTextInline, RichTextRun,
    ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextWrapping, Thickness, View,
};

#[derive(Debug, Default)]
pub struct MarkdownDialog {
    close_button_text: Option<String>,
    default_button: Option<ContentDialogButton>,
    description: String,
    on_closed: Option<Callback<ContentDialogResult>>,
    primary_button_text: Option<String>,
    text: String,
    title: String,
}

#[derive(Debug, Default)]
pub struct MarkdownLabel {
    margin: Option<Thickness>,
    text: String,
}

#[derive(Debug, Default)]
struct MarkdownLabelState {
    blocks: Vec<View>,
    bold: usize,
    heading: Option<HeadingLevel>,
    inlines: Vec<RichTextInline>,
    italic: usize,
    link: Option<String>,
    lists: Vec<Option<u64>>,
    marker: Option<String>,
}

impl MarkdownDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn close_button_text(mut self, close_button_text: impl Into<String>) -> Self {
        self.close_button_text = Some(close_button_text.into());
        self
    }

    pub const fn default_button(mut self, default_button: ContentDialogButton) -> Self {
        self.default_button = Some(default_button);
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

    pub fn primary_button_text(mut self, primary_button_text: impl Into<String>) -> Self {
        self.primary_button_text = Some(primary_button_text.into());
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn view(self) -> ContentDialog {
        let scroll_viewer = ScrollViewer::new()
            .grid_row(1)
            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .content(
                MarkdownLabel::new()
                    .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                    .text(self.text),
            );
        let mut dialog = ContentDialog::new()
            .is_open(true)
            .title(self.title)
            .content(if self.description.is_empty() {
                View::from(scroll_viewer)
            } else {
                View::from(
                    Grid::new()
                        .rows([GridLength::Auto, GridLength::STAR])
                        .row_spacing(12.0)
                        .children((
                            TextBlock::new()
                                .text(self.description)
                                .text_wrapping(TextWrapping::Wrap)
                                .opacity(0.7),
                            scroll_viewer,
                        )),
                )
            });
        if let Some(text) = self.close_button_text {
            dialog = dialog.close_button_text(text);
        }
        if let Some(button) = self.default_button {
            dialog = dialog.default_button(button);
        }
        if let Some(text) = self.primary_button_text {
            dialog = dialog.primary_button_text(text);
        }
        if let Some(callback) = self.on_closed {
            dialog = dialog.on_closed(callback);
        }
        dialog
    }
}

impl From<MarkdownDialog> for ContentDialog {
    fn from(dialog: MarkdownDialog) -> Self {
        dialog.view()
    }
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
        let mut state = MarkdownLabelState::default();
        for event in Parser::new_ext(&self.text, Options::ENABLE_STRIKETHROUGH) {
            state.read(event);
        }
        StackPanel::new()
            .margin(self.margin.unwrap_or_else(|| Thickness::uniform(0.0)))
            .spacing(4.0)
            .children(state.into_blocks())
            .into()
    }
}

impl From<MarkdownLabel> for View {
    fn from(label: MarkdownLabel) -> Self {
        label.view()
    }
}

impl MarkdownLabelState {
    fn flush(&mut self) {
        if let Some(&mut RichTextInline::Run(ref mut run)) = self.inlines.last_mut()
            && run.text.ends_with('\n')
        {
            run.text.pop();
        }
        let font_size = match self.heading {
            Some(HeadingLevel::H1) => 20.0,
            Some(HeadingLevel::H2) => 17.0,
            Some(_) => 15.0,
            None => 14.0,
        };
        let indent = 20.0 * self.lists.len().to_f64().unwrap_or_default();
        let top = if self.heading.is_some() && !self.blocks.is_empty() {
            12.0
        } else {
            0.0
        };
        self.blocks.push(
            Grid::new()
                .columns([GridLength::Pixel(indent), GridLength::STAR])
                .margin(Thickness::new(0.0, top, 0.0, 0.0))
                .children((
                    TextBlock::new()
                        .grid_column(0)
                        .margin(Thickness::new((indent - 20.0).max(0.0), 0.0, 0.0, 0.0))
                        .text(self.marker.take().unwrap_or_default()),
                    RichTextBlock::new()
                        .grid_column(1)
                        .font_size(font_size)
                        .text_wrapping(TextWrapping::Wrap)
                        .paragraphs(RichText::single_paragraph(mem::take(&mut self.inlines))),
                ))
                .into(),
        );
    }

    fn into_blocks(self) -> Vec<View> {
        self.blocks
    }

    fn push_text(&mut self, text: CowStr) {
        self.inlines.push(if let Some(ref uri) = self.link {
            RichTextInline::Hyperlink(RichTextHyperlink {
                text: text.into_string(),
                uri: uri.clone(),
            })
        } else {
            RichTextInline::Run(RichTextRun {
                text: text.into_string(),
                is_bold: self.bold > 0 || self.heading.is_some(),
                is_italic: self.italic > 0,
            })
        });
    }

    fn read(&mut self, event: Event) {
        let is_block_boundary = matches!(
            event,
            Event::Rule
                | Event::Start(
                    Tag::CodeBlock(_)
                        | Tag::Heading { .. }
                        | Tag::HtmlBlock
                        | Tag::Item
                        | Tag::List(_)
                        | Tag::Paragraph
                )
                | Event::End(
                    TagEnd::CodeBlock
                        | TagEnd::Heading(_)
                        | TagEnd::HtmlBlock
                        | TagEnd::Item
                        | TagEnd::List(_)
                        | TagEnd::Paragraph
                )
        );
        let ends_marker_row = self.marker.is_some()
            && matches!(event, Event::Start(Tag::List(_)) | Event::End(TagEnd::Item));
        if is_block_boundary && (!self.inlines.is_empty() || ends_marker_row) {
            self.flush();
        }
        match event {
            Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) | Event::Text(text) => {
                self.push_text(text);
            }
            Event::End(TagEnd::Emphasis) => self.italic -= 1,
            Event::End(TagEnd::Heading(_)) => self.heading = None,
            Event::End(TagEnd::Link) => self.link = None,
            Event::End(TagEnd::List(_)) => {
                self.lists.pop();
            }
            Event::End(TagEnd::Strong) => self.bold -= 1,
            Event::HardBreak => self.inlines.push(RichTextInline::LineBreak),
            Event::SoftBreak => self
                .inlines
                .push(RichTextInline::Run(RichTextRun::plain(" "))),
            Event::Start(Tag::Emphasis) => self.italic += 1,
            Event::Start(Tag::Heading { level, .. }) => self.heading = Some(level),
            Event::Start(Tag::Item) => self.start_item(),
            Event::Start(Tag::Link {
                dest_url,
                link_type,
                ..
            }) => self.start_link(link_type, dest_url),
            Event::Start(Tag::List(start)) => self.lists.push(start),
            Event::Start(Tag::Strong) => self.bold += 1,
            Event::DisplayMath(_)
            | Event::End(_)
            | Event::FootnoteReference(_)
            | Event::InlineMath(_)
            | Event::Rule
            | Event::Start(_)
            | Event::TaskListMarker(_) => {}
        }
    }

    fn start_item(&mut self) {
        if let Some(number) = self.lists.last_mut() {
            self.marker = Some(number.as_mut().map_or_else(
                || "\u{2022}".to_owned(),
                |number| {
                    *number += 1;
                    format!("{}.", *number - 1)
                },
            ));
        }
    }

    fn start_link(&mut self, link_type: LinkType, dest_url: CowStr) {
        let url = if link_type == LinkType::Email {
            format!("mailto:{dest_url}")
        } else {
            dest_url.into_string()
        };
        self.link = Uri::CreateUri(&HSTRING::from(url.as_str()))
            .is_ok()
            .then_some(url);
    }
}

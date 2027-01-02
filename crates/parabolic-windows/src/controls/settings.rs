use parabolic_core::translation;
use std::iter;
use windows_reactor::{
    Border, Callback, Expander, FontWeight, Grid, GridLength, HorizontalAlignment,
    IntoPayloadCallback, ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextWrapping,
    ThemeBrush, Thickness, ToggleSwitch, VerticalAlignment, View,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ContentAlignment {
    #[default]
    Right,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsCardStyle {
    Card,
    ExpanderHeader,
    ExpanderItem,
    ExpanderItemSeparated,
}

#[derive(Debug)]
pub struct SettingsCard {
    content: Option<View>,
    content_alignment: ContentAlignment,
    description: Option<String>,
    header: String,
    icon: Option<View>,
    is_enabled: bool,
    toggle: Option<(bool, Callback<bool>)>,
}

#[derive(Debug, Default)]
pub struct SettingsExpander {
    card: SettingsCard,
    is_expanded: bool,
    items: Vec<SettingsCard>,
    on_is_expanded_changed: Option<Callback<bool>>,
}

#[derive(Debug, Default)]
pub struct SettingsLayout {
    cards: Vec<View>,
    title: String,
}

impl SettingsCard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn content(mut self, content: impl Into<View>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub const fn content_alignment(mut self, content_alignment: ContentAlignment) -> Self {
        self.content_alignment = content_alignment;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = header.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<View>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub const fn is_enabled(mut self, is_enabled: bool) -> Self {
        self.is_enabled = is_enabled;
        self
    }

    pub fn toggle(mut self, is_on: bool, on_toggled: impl IntoPayloadCallback<bool>) -> Self {
        self.toggle = Some((is_on, on_toggled.into_payload_callback()));
        self
    }

    pub fn view(self, style: SettingsCardStyle) -> View {
        let content = if let Some((is_on, on_toggled)) = self.toggle {
            ToggleSwitch::new()
                .min_width(0.0)
                .automation_name(self.header.clone())
                .is_enabled(self.is_enabled)
                .on_content(translation::_g("On"))
                .off_content(translation::_g("Off"))
                .is_on(is_on)
                .on_toggled(on_toggled)
                .into()
        } else {
            self.content.unwrap_or_else(|| View::from(Border::new()))
        };
        let heading = Grid::new()
            .grid_column(0)
            .columns([GridLength::Auto, GridLength::STAR])
            .column_spacing(if self.icon.is_some() { 16.0 } else { 0.0 })
            .children((
                Border::new()
                    .grid_column(0)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(self.icon.unwrap_or_else(|| View::from(Border::new()))),
                StackPanel::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children(
                        iter::once(View::from(
                            TextBlock::new()
                                .text(self.header)
                                .text_wrapping(TextWrapping::Wrap),
                        ))
                        .chain(
                            self.description
                                .filter(|description| !description.is_empty())
                                .map(|description| {
                                    View::from(
                                        TextBlock::new()
                                            .text(description)
                                            .font_size(12.0)
                                            .opacity(0.7)
                                            .text_wrapping(TextWrapping::Wrap),
                                    )
                                }),
                        )
                        .collect::<Vec<View>>(),
                    ),
            ));
        let border = match style {
            SettingsCardStyle::Card => Border::new()
                .background(ThemeBrush::CardBackground)
                .border_brush(ThemeBrush::CardStroke)
                .border_thickness(1.0)
                .corner_radius(4.0)
                .padding(Thickness::xy(16.0, 12.0)),
            SettingsCardStyle::ExpanderHeader => Border::new().padding(Thickness::xy(0.0, 12.0)),
            SettingsCardStyle::ExpanderItem => {
                Border::new().padding(Thickness::new(16.0, 12.0, 44.0, 12.0))
            }
            SettingsCardStyle::ExpanderItemSeparated => Border::new()
                .border_brush(ThemeBrush::CardStroke)
                .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
                .padding(Thickness::new(16.0, 12.0, 44.0, 12.0)),
        };
        border
            .min_height(68.0)
            .opacity(if self.is_enabled { 1.0 } else { 0.55 })
            .content(match self.content_alignment {
                ContentAlignment::Right => View::from(
                    Grid::new()
                        .columns([GridLength::STAR, GridLength::Auto])
                        .column_spacing(16.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children((
                            heading,
                            Border::new()
                                .grid_column(1)
                                .vertical_alignment(VerticalAlignment::Center)
                                .content(content),
                        )),
                ),
                ContentAlignment::Vertical => View::from(
                    StackPanel::new()
                        .spacing(8.0)
                        .vertical_alignment(VerticalAlignment::Center)
                        .children((heading, content)),
                ),
            })
            .into()
    }
}

impl Default for SettingsCard {
    fn default() -> Self {
        Self {
            content: None,
            content_alignment: ContentAlignment::default(),
            description: None,
            header: String::new(),
            icon: None,
            is_enabled: true,
            toggle: None,
        }
    }
}

impl SettingsExpander {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn content(mut self, content: impl Into<View>) -> Self {
        self.card = self.card.content(content);
        self
    }

    pub fn content_alignment(mut self, content_alignment: ContentAlignment) -> Self {
        self.card = self.card.content_alignment(content_alignment);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.card = self.card.description(description);
        self
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.card = self.card.header(header);
        self
    }

    pub const fn is_expanded(mut self, is_expanded: bool) -> Self {
        self.is_expanded = is_expanded;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SettingsCard>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn on_is_expanded_changed(mut self, callback: impl IntoPayloadCallback<bool>) -> Self {
        self.on_is_expanded_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn toggle(mut self, is_on: bool, on_toggled: impl IntoPayloadCallback<bool>) -> Self {
        self.card = self.card.toggle(is_on, on_toggled);
        self
    }

    pub fn view(self) -> View {
        let view = Expander::new()
            .is_expanded(self.is_expanded)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Stretch)
            .header(self.card.view(SettingsCardStyle::ExpanderHeader))
            .content(
                StackPanel::new()
                    .margin(Thickness::uniform(-16.0))
                    .children(
                        self.items
                            .into_iter()
                            .enumerate()
                            .map(|(index, item)| {
                                item.view(if index == 0 {
                                    SettingsCardStyle::ExpanderItem
                                } else {
                                    SettingsCardStyle::ExpanderItemSeparated
                                })
                            })
                            .collect::<Vec<View>>(),
                    ),
            );
        if let Some(callback) = self.on_is_expanded_changed {
            view.on_is_expanded_changed(callback).into()
        } else {
            view.into()
        }
    }
}

impl SettingsLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cards(mut self, cards: impl IntoIterator<Item = View>) -> Self {
        self.cards = cards.into_iter().collect();
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn view(self) -> View {
        Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .row_spacing(6.0)
            .children((
                StackPanel::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .max_width(1000.0)
                    .children((TextBlock::new()
                        .text(self.title)
                        .font_size(22.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .text_wrapping(TextWrapping::Wrap),)),
                ScrollViewer::new()
                    .grid_row(1)
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        Grid::new().children((StackPanel::new()
                            .spacing(4.0)
                            .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                            .max_width(1000.0)
                            .children(self.cards),)),
                    ),
            ))
            .into()
    }
}

impl From<SettingsCard> for View {
    fn from(card: SettingsCard) -> Self {
        card.view(SettingsCardStyle::Card)
    }
}

impl From<SettingsExpander> for View {
    fn from(expander: SettingsExpander) -> Self {
        expander.view()
    }
}

impl From<SettingsLayout> for View {
    fn from(layout: SettingsLayout) -> Self {
        layout.view()
    }
}

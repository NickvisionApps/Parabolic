use crate::helpers::traits::FontIconExt;
use parabolic_core::translation;
use std::rc::Rc;
use windows_reactor::{
    Button, ButtonStyle, Callback, Flyout, FlyoutExt, FlyoutPlacement, FontIcon,
    IntoPayloadCallback, ItemsRepeater, Key, Orientation, ScrollBarVisibility, ScrollViewer,
    StackPanel, TextBox, Thickness, TooltipExt, View, VirtualSource, keyed,
};

#[derive(Debug, Default)]
pub struct IconPicker {
    default_icon: String,
    enabled: bool,
    icon: String,
    on_icon_selected: Option<Callback<Rc<str>>>,
    on_search_changed: Option<Callback<Rc<str>>>,
    search: String,
}

impl IconPicker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn default_icon(mut self, default_icon: impl Into<String>) -> Self {
        self.default_icon = default_icon.into();
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn on_icon_selected(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_icon_selected = Some(callback.into_payload_callback());
        self
    }

    pub fn on_search_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_search_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = search.into();
        self
    }

    pub fn view(self) -> View {
        let search = self.search.to_lowercase();
        let glyphs: Rc<Vec<_>> = Rc::new(
            include_str!("../../../../resources/windows/glyphs.txt")
                .lines()
                .filter_map(|line| line.split_once(' '))
                .filter(|(_, name)| name.to_lowercase().contains(search.trim()))
                .collect(),
        );
        let default_icon = self.default_icon;
        let on_icon_selected = self.on_icon_selected;
        let mut search_box = TextBox::new()
            .placeholder_text(translation::_g("Search icons…"))
            .automation_name(translation::_g("Search icons…"))
            .text(&self.search);
        if let Some(callback) = self.on_search_changed {
            search_box = search_box.on_text_changed(callback);
        }
        StackPanel::new()
            .keyed_children([keyed(
                self.icon.clone(),
                Button::new()
                    .width(40.0)
                    .height(40.0)
                    .padding(0.0)
                    .is_enabled(self.enabled)
                    .automation_name(translation::_g("Choose Icon"))
                    .content(
                        FontIcon::new()
                            .code_or(&self.icon, &default_icon)
                            .font_size(16.0),
                    )
                    .tooltip(translation::_g("Choose Icon"))
                    .flyout_with(
                        Flyout::rich(
                            StackPanel::new().width(292.0).spacing(8.0).children((
                                search_box,
                                ScrollViewer::new()
                                    .height(280.0)
                                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                                    .content(ItemsRepeater::new().virtual_source(
                                        VirtualSource::new(
                                            0,
                                            glyphs.len().div_ceil(7),
                                            Key::from,
                                            move |row| -> View {
                                                StackPanel::new()
                                                    .orientation(Orientation::Horizontal)
                                                    .margin(Thickness::new(0.0, 0.0, 12.0, 0.0))
                                                    .keyed_children(
                                                        glyphs.iter().skip(row * 7).take(7).map(
                                                            |&(code, name)| {
                                                                let on_icon_selected =
                                                                    on_icon_selected.clone();
                                                                keyed(
                                                                    code,
                                                                    Button::new()
                                                                        .style(ButtonStyle::Subtle)
                                                                        .width(40.0)
                                                                        .height(40.0)
                                                                        .padding(0.0)
                                                                        .automation_name(name)
                                                                        .content(
                                                                            FontIcon::new()
                                                                                .code_or(
                                                                                    code,
                                                                                    &default_icon,
                                                                                )
                                                                                .font_size(16.0),
                                                                        )
                                                                        .on_click(move || {
                                                                            if let Some(callback) =
                                                                                &on_icon_selected
                                                                            {
                                                                                callback.call(
                                                                                    Rc::from(code),
                                                                                );
                                                                            }
                                                                        })
                                                                        .tooltip(name),
                                                                )
                                                            },
                                                        ),
                                                    )
                                                    .into()
                                            },
                                        ),
                                    )),
                            )),
                        )
                        .placement(FlyoutPlacement::BottomEdgeAlignedLeft),
                    ),
            )])
            .into()
    }
}

impl From<IconPicker> for View {
    fn from(picker: IconPicker) -> Self {
        picker.view()
    }
}

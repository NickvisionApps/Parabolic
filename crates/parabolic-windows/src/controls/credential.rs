use crate::{
    controls::{
        icon::IconPicker,
        settings::{ContentAlignment, SettingsCard},
    },
    helpers::traits::FontIconExt,
};
use parabolic_core::translation;
use std::rc::Rc;
use windows_reactor::{
    Border, Button, ButtonStyle, Callback, FontIcon, Grid, GridLength, HorizontalAlignment,
    IntoPayloadCallback, IntoUnitCallback, KeyEventInfo, KeyedView, ListBox, ListBoxItem,
    Orientation, PasswordBox, PasswordRevealMode, RoutedCallback, ScrollBarVisibility,
    ScrollViewer, StackPanel, TextBlock, TextBox, TextWrapping, Thickness, TooltipExt,
    VerticalAlignment, View, VirtualKey, keyed,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialField {
    Icon,
    Name,
    Note,
    Password,
    Url,
    Username,
}

#[derive(Debug, Default)]
pub struct CredentialDetails {
    can_add: bool,
    created: String,
    enabled: bool,
    icon: String,
    icon_search: String,
    is_draft: bool,
    modified: String,
    name: String,
    name_taken: bool,
    note: String,
    on_add: Option<Callback<()>>,
    on_back: Option<Callback<()>>,
    on_cancel: Option<Callback<()>>,
    on_focus_lost: Option<Callback<CredentialField>>,
    on_icon_search_changed: Option<Callback<Rc<str>>>,
    on_icon_selected: Option<Callback<Rc<str>>>,
    on_name_changed: Option<Callback<Rc<str>>>,
    on_note_changed: Option<Callback<Rc<str>>>,
    on_password_changed: Option<Callback<Rc<str>>>,
    on_remove: Option<Callback<()>>,
    on_reveal: Option<Callback<()>>,
    on_submitted: Option<Callback<CredentialField>>,
    on_url_changed: Option<Callback<Rc<str>>>,
    on_username_changed: Option<Callback<Rc<str>>>,
    password: String,
    revealed: bool,
    url: String,
    username: String,
}

#[derive(Debug, Default)]
pub struct CredentialList {
    items: Vec<KeyedView>,
    locked: bool,
    on_add: Option<Callback<()>>,
    on_search_changed: Option<Callback<Rc<str>>>,
    on_selection_changed: Option<Callback<Option<Rc<str>>>>,
    search: String,
}

impl CredentialDetails {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn can_add(mut self, can_add: bool) -> Self {
        self.can_add = can_add;
        self
    }

    pub fn created(mut self, created: impl Into<String>) -> Self {
        self.created = created.into();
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

    pub fn icon_search(mut self, icon_search: impl Into<String>) -> Self {
        self.icon_search = icon_search.into();
        self
    }

    pub fn is_draft(mut self, is_draft: bool) -> Self {
        self.is_draft = is_draft;
        self
    }

    pub fn modified(mut self, modified: impl Into<String>) -> Self {
        self.modified = modified.into();
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn name_taken(mut self, name_taken: bool) -> Self {
        self.name_taken = name_taken;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn on_add(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_add = Some(callback.into_unit_callback());
        self
    }

    pub fn on_back(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_back = Some(callback.into_unit_callback());
        self
    }

    pub fn on_cancel(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_cancel = Some(callback.into_unit_callback());
        self
    }

    pub fn on_focus_lost(mut self, callback: impl IntoPayloadCallback<CredentialField>) -> Self {
        self.on_focus_lost = Some(callback.into_payload_callback());
        self
    }

    pub fn on_icon_search_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_icon_search_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_icon_selected(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_icon_selected = Some(callback.into_payload_callback());
        self
    }

    pub fn on_name_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_name_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_note_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_note_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_password_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_password_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_remove(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_remove = Some(callback.into_unit_callback());
        self
    }

    pub fn on_reveal(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_reveal = Some(callback.into_unit_callback());
        self
    }

    pub fn on_submitted(mut self, callback: impl IntoPayloadCallback<CredentialField>) -> Self {
        self.on_submitted = Some(callback.into_payload_callback());
        self
    }

    pub fn on_url_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_url_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_username_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_username_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = password.into();
        self
    }

    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = username.into();
        self
    }

    pub fn view(self) -> View {
        let mut picker = IconPicker::new()
            .default_icon("E8D7")
            .enabled(self.enabled)
            .icon(self.icon)
            .search(self.icon_search);
        if let Some(callback) = self.on_icon_search_changed {
            picker = picker.on_search_changed(callback);
        }
        if let Some(callback) = self.on_icon_selected {
            picker = picker.on_icon_selected(callback);
        }
        let mut name_box = TextBox::new()
            .header(if self.name_taken {
                translation::_g("Name (Already Exists)")
            } else {
                translation::_g("Name")
            })
            .is_enabled(self.enabled)
            .text(self.name);
        if let Some(callback) = self.on_name_changed {
            name_box = name_box.on_text_changed(callback);
        }
        let mut username_box = TextBox::new()
            .header(translation::_g("Username"))
            .is_enabled(self.enabled)
            .text(self.username);
        if let Some(callback) = self.on_username_changed {
            username_box = username_box.on_text_changed(callback);
        }
        let mut password_box = PasswordBox::new()
            .grid_column(0)
            .header(translation::_g("Password"))
            .is_enabled(self.enabled)
            .password_reveal_mode(if self.revealed {
                PasswordRevealMode::Visible
            } else {
                PasswordRevealMode::Hidden
            })
            .password(self.password);
        if let Some(callback) = self.on_password_changed {
            password_box = password_box.on_password_changed(callback);
        }
        let reveal_label = if self.revealed {
            translation::_g("Hide Password")
        } else {
            translation::_g("Show Password")
        };
        let mut reveal_button = Button::new()
            .grid_column(1)
            .vertical_alignment(VerticalAlignment::Bottom)
            .is_enabled(self.enabled)
            .automation_name(&reveal_label)
            .content(
                FontIcon::new()
                    .glyph(if self.revealed {
                        "\u{ED1A}"
                    } else {
                        "\u{E7B3}"
                    })
                    .font_size(16.0),
            );
        if let Some(callback) = self.on_reveal {
            reveal_button = reveal_button.on_click(callback);
        }
        let mut url_box = TextBox::new()
            .header(translation::_g("URL"))
            .is_enabled(self.enabled)
            .text(self.url);
        if let Some(callback) = self.on_url_changed {
            url_box = url_box.on_text_changed(callback);
        }
        let mut note_box = TextBox::new()
            .header(translation::_g("Note"))
            .is_enabled(self.enabled)
            .accepts_return(true)
            .text_wrapping(TextWrapping::Wrap)
            .height(96.0)
            .text(self.note);
        if let Some(callback) = self.on_note_changed {
            note_box = note_box.on_text_changed(callback);
        }
        let focus_lost = self.on_focus_lost;
        let submitted = self.on_submitted;
        let mut fields = Vec::new();
        fields.push(View::from(
            Grid::new()
                .columns([
                    GridLength::Auto,
                    GridLength::STAR,
                    GridLength::Auto,
                    GridLength::Auto,
                ])
                .column_spacing(12.0)
                .children((
                    if let Some(callback) = self.on_back {
                        Button::new()
                            .grid_column(0)
                            .vertical_alignment(VerticalAlignment::Bottom)
                            .automation_name(translation::_g("Back"))
                            .content(FontIcon::new().glyph("\u{E72B}").font_size(16.0))
                            .on_click(callback)
                            .tooltip(translation::_g("Back"))
                    } else {
                        View::from(Border::new())
                    },
                    Border::new()
                        .grid_column(1)
                        .on_preview_key_down(RoutedCallback::new({
                            let submitted = submitted.clone();
                            move |event: KeyEventInfo| {
                                if event.key == VirtualKey::ENTER
                                    && let Some(callback) = &submitted
                                {
                                    callback.call(CredentialField::Name);
                                    true
                                } else {
                                    false
                                }
                            }
                        }))
                        .on_lost_focus({
                            let focus_lost = focus_lost.clone();
                            move |_| {
                                if let Some(callback) = &focus_lost {
                                    callback.call(CredentialField::Name);
                                }
                            }
                        })
                        .content(name_box),
                    Border::new()
                        .grid_column(2)
                        .vertical_alignment(VerticalAlignment::Bottom)
                        .content(View::from(picker)),
                    if self.is_draft {
                        View::from(Border::new())
                    } else {
                        let mut remove_button = Button::new()
                            .grid_column(3)
                            .vertical_alignment(VerticalAlignment::Bottom)
                            .is_enabled(self.enabled)
                            .automation_name(translation::_g("Remove"))
                            .content(FontIcon::new().glyph("\u{E74D}").font_size(16.0));
                        if let Some(callback) = self.on_remove {
                            remove_button = remove_button.on_click(callback);
                        }
                        remove_button.tooltip(translation::_g("Remove"))
                    },
                )),
        ));
        fields.push(View::from(
            Border::new()
                .on_preview_key_down(RoutedCallback::new({
                    let submitted = submitted.clone();
                    move |event: KeyEventInfo| {
                        if event.key == VirtualKey::ENTER
                            && let Some(callback) = &submitted
                        {
                            callback.call(CredentialField::Username);
                            true
                        } else {
                            false
                        }
                    }
                }))
                .on_lost_focus({
                    let focus_lost = focus_lost.clone();
                    move |_| {
                        if let Some(callback) = &focus_lost {
                            callback.call(CredentialField::Username);
                        }
                    }
                })
                .content(username_box),
        ));
        fields.push(View::from(
            Grid::new()
                .columns([GridLength::STAR, GridLength::Auto])
                .column_spacing(8.0)
                .children((
                    Border::new()
                        .grid_column(0)
                        .on_preview_key_down(RoutedCallback::new({
                            let submitted = submitted.clone();
                            move |event: KeyEventInfo| {
                                if event.key == VirtualKey::ENTER
                                    && let Some(callback) = &submitted
                                {
                                    callback.call(CredentialField::Password);
                                    true
                                } else {
                                    false
                                }
                            }
                        }))
                        .on_lost_focus({
                            let focus_lost = focus_lost.clone();
                            move |_| {
                                if let Some(callback) = &focus_lost {
                                    callback.call(CredentialField::Password);
                                }
                            }
                        })
                        .content(password_box),
                    reveal_button.tooltip(reveal_label),
                )),
        ));
        fields.push(View::from(
            Border::new()
                .on_preview_key_down(RoutedCallback::new({
                    let submitted = submitted.clone();
                    move |event: KeyEventInfo| {
                        if event.key == VirtualKey::ENTER
                            && let Some(callback) = &submitted
                        {
                            callback.call(CredentialField::Url);
                            true
                        } else {
                            false
                        }
                    }
                }))
                .on_lost_focus({
                    let focus_lost = focus_lost.clone();
                    move |_| {
                        if let Some(callback) = &focus_lost {
                            callback.call(CredentialField::Url);
                        }
                    }
                })
                .content(url_box),
        ));
        fields.push(View::from(
            Border::new()
                .on_lost_focus(move |_| {
                    if let Some(callback) = &focus_lost {
                        callback.call(CredentialField::Note);
                    }
                })
                .content(note_box),
        ));
        if self.is_draft {
            let mut cancel_button = Button::new().content(translation::_g("Cancel"));
            if let Some(callback) = self.on_cancel.clone() {
                cancel_button = cancel_button.on_click(callback);
            }
            let mut add_button = Button::new()
                .style(ButtonStyle::Accent)
                .is_enabled(self.can_add)
                .content(translation::_g("Add"));
            if let Some(callback) = self.on_add {
                add_button = add_button.on_click(callback);
            }
            fields.push(View::from(
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .horizontal_alignment(HorizontalAlignment::Right)
                    .children((cancel_button, add_button)),
            ));
        } else {
            fields.push(View::from(
                SettingsCard::new()
                    .header(translation::_g("Created"))
                    .description(self.created)
                    .content_alignment(ContentAlignment::Right),
            ));
            fields.push(View::from(
                SettingsCard::new()
                    .header(translation::_g("Modified"))
                    .description(self.modified)
                    .content_alignment(ContentAlignment::Right),
            ));
        }
        let cancel = self.on_cancel.filter(|_| self.is_draft);
        Border::new()
            .on_preview_key_down(RoutedCallback::new(move |event: KeyEventInfo| {
                if event.key == VirtualKey::ESCAPE
                    && let Some(callback) = &cancel
                {
                    callback.call(());
                    true
                } else {
                    false
                }
            }))
            .content(
                ScrollViewer::new()
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        StackPanel::new()
                            .spacing(12.0)
                            .max_width(1000.0)
                            .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                            .children(fields),
                    ),
            )
            .into()
    }
}

impl From<CredentialDetails> for View {
    fn from(details: CredentialDetails) -> Self {
        details.view()
    }
}

impl CredentialList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn item(mut self, icon: &str, name: &str, username: &str, is_selected: bool) -> Self {
        self.items.push(keyed(
            name,
            ListBoxItem::new()
                .tag(name)
                .is_selected(is_selected)
                .content(
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(12.0)
                        .margin(Thickness::xy(0.0, 4.0))
                        .children((
                            FontIcon::new().code_or(icon, "E8D7").font_size(16.0),
                            StackPanel::new().children((
                                TextBlock::new().text(name),
                                TextBlock::new().text(username).font_size(12.0).opacity(0.7),
                            )),
                        )),
                ),
        ));
        self
    }

    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    pub fn on_add(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_add = Some(callback.into_unit_callback());
        self
    }

    pub fn on_search_changed(mut self, callback: impl IntoPayloadCallback<Rc<str>>) -> Self {
        self.on_search_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn on_selection_changed(
        mut self,
        callback: impl IntoPayloadCallback<Option<Rc<str>>>,
    ) -> Self {
        self.on_selection_changed = Some(callback.into_payload_callback());
        self
    }

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = search.into();
        self
    }

    pub fn view(self) -> View {
        let mut search_box = TextBox::new()
            .grid_column(0)
            .is_enabled(!self.locked)
            .placeholder_text(translation::_g("Search credentials…"))
            .automation_name(translation::_g("Search credentials…"))
            .text(&self.search);
        if let Some(callback) = self.on_search_changed {
            search_box = search_box.on_text_changed(callback);
        }
        let mut add_button = Button::new()
            .grid_column(1)
            .is_enabled(!self.locked)
            .automation_name(translation::_g("Add Credential"))
            .content(FontIcon::new().glyph("\u{E710}").font_size(16.0));
        if let Some(callback) = self.on_add {
            add_button = add_button.on_click(callback);
        }
        Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .row_spacing(8.0)
            .children((
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(8.0)
                    .children((
                        search_box,
                        add_button.tooltip(translation::_g("Add Credential")),
                    )),
                if self.items.is_empty() && self.search.is_empty() {
                    View::from(Border::new().grid_row(1))
                } else if self.items.is_empty() {
                    View::from(
                        TextBlock::new()
                            .grid_row(1)
                            .horizontal_alignment(HorizontalAlignment::Center)
                            .vertical_alignment(VerticalAlignment::Center)
                            .text(translation::_g("No Results Found")),
                    )
                } else {
                    let mut list = ListBox::new().grid_row(1).is_enabled(!self.locked);
                    if let Some(callback) = self.on_selection_changed {
                        list = list.on_selected_tag_changed(callback);
                    }
                    View::from(list.keyed_items(self.items))
                },
            ))
            .into()
    }
}

impl From<CredentialList> for View {
    fn from(list: CredentialList) -> Self {
        list.view()
    }
}

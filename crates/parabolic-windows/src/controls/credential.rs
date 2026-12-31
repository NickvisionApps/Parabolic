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
    Border, Button, Callback, ContentDialog, ContentDialogButton, ContentDialogResult, FontIcon,
    Grid, GridLength, IntoPayloadCallback, IntoUnitCallback, Orientation, PasswordBox,
    PasswordRevealMode, ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextBox,
    TextWrapping, ThemeBrush, Thickness, TooltipExt, VerticalAlignment, View,
};

#[derive(Debug, Default)]
pub struct CredentialCard {
    content_alignment: ContentAlignment,
    created: String,
    enabled: bool,
    icon: String,
    modified: String,
    name: String,
    on_edit: Option<Callback<()>>,
    on_remove: Option<Callback<()>>,
    username: String,
}

#[derive(Debug, Default)]
pub struct CredentialDialog {
    icon: String,
    icon_search: String,
    is_new: bool,
    loading: bool,
    name: String,
    name_taken: bool,
    note: String,
    on_closed: Option<Callback<ContentDialogResult>>,
    on_icon_search_changed: Option<Callback<Rc<str>>>,
    on_icon_selected: Option<Callback<Rc<str>>>,
    on_name_changed: Option<Callback<Rc<str>>>,
    on_note_changed: Option<Callback<Rc<str>>>,
    on_password_changed: Option<Callback<Rc<str>>>,
    on_reveal_requested: Option<Callback<()>>,
    on_url_changed: Option<Callback<Rc<str>>>,
    on_username_changed: Option<Callback<Rc<str>>>,
    password: String,
    revealed: bool,
    url: String,
    username: String,
}

impl CredentialCard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn content_alignment(mut self, content_alignment: ContentAlignment) -> Self {
        self.content_alignment = content_alignment;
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

    pub fn modified(mut self, modified: impl Into<String>) -> Self {
        self.modified = modified.into();
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn on_edit(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_edit = Some(callback.into_unit_callback());
        self
    }

    pub fn on_remove(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_remove = Some(callback.into_unit_callback());
        self
    }

    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = username.into();
        self
    }

    pub fn view(self) -> View {
        let mut edit_button = Button::new()
            .is_enabled(self.enabled)
            .automation_name(translation::_g("Edit"))
            .content(FontIcon::new().glyph("\u{E70F}").font_size(16.0));
        if let Some(callback) = self.on_edit {
            edit_button = edit_button.on_click(callback);
        }
        let mut remove_button = Button::new()
            .is_enabled(self.enabled)
            .automation_name(translation::_g("Remove"))
            .content(FontIcon::new().glyph("\u{E738}").font_size(16.0));
        if let Some(callback) = self.on_remove {
            remove_button = remove_button.on_click(callback);
        }
        let mut description = self.username;
        if !description.is_empty() {
            description.push('\n');
        }
        description.push_str(&translation::_f("Created: {0}", &[&self.created]));
        description.push_str(" · ");
        description.push_str(&translation::_f("Modified: {0}", &[&self.modified]));
        SettingsCard::new()
            .icon(FontIcon::new().code_or(&self.icon, "E8D7").font_size(20.0))
            .header(self.name)
            .description(description)
            .content_alignment(self.content_alignment)
            .content(
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        edit_button.tooltip(translation::_g("Edit")),
                        remove_button.tooltip(translation::_g("Remove")),
                    )),
            )
            .into()
    }
}

impl From<CredentialCard> for View {
    fn from(card: CredentialCard) -> Self {
        card.view()
    }
}

impl CredentialDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn icon_search(mut self, icon_search: impl Into<String>) -> Self {
        self.icon_search = icon_search.into();
        self
    }

    pub fn is_new(mut self, is_new: bool) -> Self {
        self.is_new = is_new;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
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

    pub fn on_closed(mut self, callback: impl IntoPayloadCallback<ContentDialogResult>) -> Self {
        self.on_closed = Some(callback.into_payload_callback());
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

    pub fn on_reveal_requested(mut self, callback: impl IntoUnitCallback) -> Self {
        self.on_reveal_requested = Some(callback.into_unit_callback());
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

    pub fn view(self) -> ContentDialog {
        let mut picker = IconPicker::new()
            .default_icon("E8D7")
            .icon(self.icon)
            .search(self.icon_search);
        if let Some(callback) = self.on_icon_search_changed {
            picker = picker.on_search_changed(callback);
        }
        if let Some(callback) = self.on_icon_selected {
            picker = picker.on_icon_selected(callback);
        }
        let mut name_box = TextBox::new()
            .grid_column(0)
            .header(format!("{0} *", translation::_g("Name")))
            .placeholder_text(translation::_g("Enter a name"))
            .text(&self.name);
        if let Some(callback) = self.on_name_changed {
            name_box = name_box.on_text_changed(callback);
        }
        let mut username_box = TextBox::new()
            .header(translation::_g("Username"))
            .placeholder_text(translation::_g("Enter a username"))
            .text(self.username);
        if let Some(callback) = self.on_username_changed {
            username_box = username_box.on_text_changed(callback);
        }
        let mut password_box = PasswordBox::new()
            .header(format!("{0} *", translation::_g("Password")))
            .placeholder_text(translation::_g("Enter a password"))
            .is_enabled(!self.loading)
            .password(&self.password);
        if let Some(callback) = self.on_password_changed {
            password_box = password_box.on_password_changed(callback);
        }
        let mut url_box = TextBox::new()
            .header(translation::_g("URL"))
            .placeholder_text(translation::_g("https://example.com"))
            .text(self.url);
        if let Some(callback) = self.on_url_changed {
            url_box = url_box.on_text_changed(callback);
        }
        let mut note_box = TextBox::new()
            .header(translation::_g("Note"))
            .placeholder_text(translation::_g("Enter a note"))
            .accepts_return(true)
            .text_wrapping(TextWrapping::Wrap)
            .height(96.0)
            .text(self.note);
        if let Some(callback) = self.on_note_changed {
            note_box = note_box.on_text_changed(callback);
        }
        let mut fields = vec![
            View::from(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(8.0)
                    .children((
                        name_box,
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Bottom)
                            .content(View::from(picker)),
                    )),
            ),
            View::from(username_box),
        ];
        if self.is_new {
            fields.push(View::from(password_box));
        } else {
            let label = if self.revealed {
                translation::_g("Hide Password")
            } else {
                translation::_g("Show Password")
            };
            let mut reveal_button = Button::new()
                .width(32.0)
                .height(32.0)
                .padding(0.0)
                .is_enabled(!self.loading)
                .automation_name(&label)
                .content(
                    FontIcon::new()
                        .glyph(if self.revealed {
                            "\u{ED1A}"
                        } else {
                            "\u{E7B3}"
                        })
                        .font_size(16.0),
                );
            if let Some(callback) = self.on_reveal_requested {
                reveal_button = reveal_button.on_click(callback);
            }
            fields.push(View::from(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(8.0)
                    .children((
                        password_box.password_reveal_mode(if self.revealed {
                            PasswordRevealMode::Visible
                        } else {
                            PasswordRevealMode::Hidden
                        }),
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Bottom)
                            .content(reveal_button.tooltip(label)),
                    )),
            ));
        }
        fields.push(View::from(url_box));
        fields.push(View::from(note_box));
        if self.name_taken {
            fields.push(View::from(
                TextBlock::new()
                    .text(translation::_g(
                        "A credential with that name already exists.",
                    ))
                    .font_size(12.0)
                    .foreground(ThemeBrush::SystemCritical)
                    .text_wrapping(TextWrapping::Wrap),
            ));
        }
        let mut dialog = ContentDialog::new()
            .is_open(true)
            .title(if self.is_new {
                translation::_g("Add Credential")
            } else {
                translation::_g("Edit Credential")
            })
            .content(
                ScrollViewer::new()
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        StackPanel::new()
                            .width(400.0)
                            .spacing(12.0)
                            .margin(Thickness::new(0.0, 0.0, 16.0, 0.0))
                            .children(fields),
                    ),
            )
            .is_primary_button_enabled(
                !self.loading && !self.name.trim().is_empty() && !self.password.trim().is_empty(),
            )
            .primary_button_text(if self.is_new {
                translation::_g("Add")
            } else {
                translation::_g("Save")
            })
            .close_button_text(translation::_g("Cancel"))
            .default_button(ContentDialogButton::Primary);
        if let Some(callback) = self.on_closed {
            dialog = dialog.on_closed(callback);
        }
        dialog
    }
}

impl From<CredentialDialog> for ContentDialog {
    fn from(dialog: CredentialDialog) -> Self {
        dialog.view()
    }
}

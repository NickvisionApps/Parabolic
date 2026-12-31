use crate::{
    controls::{
        credential::{CredentialDetails, CredentialField, CredentialList},
        error::ErrorDialog,
        settings::ContentAlignment,
    },
    helpers::traits::DateTimeFormatterExt,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::rc::Rc;
use windows::Globalization::DateTimeFormatting::DateTimeFormatter;
use windows_reactor::{
    Border, Button, ButtonStyle, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, FontIcon, FontWeight, Grid, GridLength,
    HorizontalAlignment, StackPanel, TextBlock, TextWrapping, Thickness, VerticalAlignment, View,
    ViewContext,
};

#[derive(Debug)]
enum KeyringPageDialog {
    Error(String),
    Remove(String),
}

#[derive(Debug, Clone)]
pub enum KeyringPageMessage {
    AddRequested,
    Added(Result<String, String>),
    BackRequested,
    CancelRequested,
    CreateRequested,
    DialogClosed(ContentDialogResult),
    FieldFocusLost(CredentialField),
    FieldSubmitted(CredentialField),
    IconSearchChanged(String),
    IconSelected(String),
    NameChanged(String),
    NoteChanged(String),
    PasswordChanged(String),
    PasswordLoaded(String, Result<String, String>),
    RemoveRequested,
    Removed(Result<(), String>),
    RevealToggled,
    Saved(Result<(), String>),
    SearchChanged(String),
    SelectionChanged(Option<String>),
    UrlChanged(String),
    UsernameChanged(String),
}

#[derive(Debug, Clone)]
enum KeyringPageTarget {
    Draft,
    Saved(String),
}

#[derive(Debug, Default)]
pub struct KeyringPage {
    busy: bool,
    credentials: Vec<Credential>,
    dialog: Option<KeyringPageDialog>,
    icon: String,
    icon_search: String,
    name: String,
    note: String,
    password: String,
    revealed: bool,
    search: String,
    stored_password: Option<String>,
    target: Option<KeyringPageTarget>,
    url: String,
    username: String,
}

impl KeyringPage {
    fn add_credential(&mut self) {
        self.target = Some(KeyringPageTarget::Draft);
        self.show_fields(&Credential::default());
    }

    fn cancel_draft(&mut self) {
        if !self.busy {
            self.target = None;
        }
    }

    fn commit(&mut self, field: CredentialField, context: &ComponentContext<Self>) {
        if let Some(KeyringPageTarget::Saved(original_name)) = self.target.clone()
            && let Some(password) = self.stored_password.clone()
            && let Some(index) = self
                .credentials
                .iter()
                .position(|credential| credential.name() == original_name)
        {
            let mut credential = self.credentials[index].clone();
            credential.set_password(&password);
            match field {
                CredentialField::Icon => credential.set_icon(&self.icon),
                CredentialField::Name => {
                    if self.name.trim().is_empty() {
                        self.name = original_name.clone();
                    } else if !self.is_name_taken() {
                        credential.set_name(self.name.trim());
                    }
                }
                CredentialField::Note => credential.set_note(&self.note),
                CredentialField::Password => {
                    if self.password.trim().is_empty() {
                        self.password = password.clone();
                    } else {
                        credential.set_password(&self.password);
                    }
                }
                CredentialField::Url => credential.set_url(self.url.trim()),
                CredentialField::Username => credential.set_username(&self.username),
            }
            let current = &self.credentials[index];
            if credential.icon() != current.icon()
                || credential.name() != current.name()
                || credential.note() != current.note()
                || credential.password() != password
                || credential.url() != current.url()
                || credential.username() != current.username()
            {
                self.stored_password = Some(credential.password().to_owned());
                self.target = Some(KeyringPageTarget::Saved(credential.name().to_owned()));
                if credential.password() == password {
                    credential.set_password("");
                    if let Err(error) = keyring::update(&credential) {
                        self.target = None;
                        self.dialog = Some(KeyringPageDialog::Error(error.to_string()));
                    }
                    self.reload();
                } else {
                    self.busy = true;
                    context.spawn_background(move |_| {
                        KeyringPageMessage::Saved(
                            keyring::update(&credential).map_err(|error| error.to_string()),
                        )
                    });
                }
            }
        }
    }

    fn create_credential(&mut self, context: &ComponentContext<Self>) {
        if !self.name.trim().is_empty()
            && !self.password.trim().is_empty()
            && !self.is_name_taken()
            && !self.busy
        {
            let mut credential = Credential::new(
                self.name.trim(),
                self.url.trim(),
                &self.username,
                &self.password,
            );
            credential.set_icon(&self.icon);
            credential.set_note(&self.note);
            self.busy = true;
            context.spawn_background(move |_| {
                KeyringPageMessage::Added(
                    keyring::add(&credential)
                        .map(|()| credential.name().to_owned())
                        .map_err(|error| error.to_string()),
                )
            });
        }
    }

    fn go_back(&mut self) {
        self.target = None;
    }

    fn is_name_taken(&self) -> bool {
        let name = self.name.trim().to_lowercase();
        let current = match &self.target {
            Some(KeyringPageTarget::Saved(current)) => Some(current.as_str()),
            _ => None,
        };
        self.credentials.iter().any(|credential| {
            Some(credential.name()) != current && credential.name().to_lowercase() == name
        })
    }

    fn on_added(&mut self, result: Result<String, String>, context: &ComponentContext<Self>) {
        self.busy = false;
        match result {
            Ok(name) => {
                self.search.clear();
                self.reload();
                if matches!(self.target, Some(KeyringPageTarget::Draft)) {
                    self.select(name, context);
                }
            }
            Err(error) => self.dialog = Some(KeyringPageDialog::Error(error)),
        }
    }

    fn on_dialog_closed(&mut self, result: ContentDialogResult, context: &ComponentContext<Self>) {
        if let Some(KeyringPageDialog::Remove(name)) = self.dialog.take()
            && result == ContentDialogResult::Primary
            && let Some(id) = self
                .credentials
                .iter()
                .find(|credential| credential.name() == name)
                .map(|credential| credential.id().to_owned())
        {
            self.busy = true;
            context.spawn_background(move |_| {
                KeyringPageMessage::Removed(keyring::remove(&id).map_err(|error| error.to_string()))
            });
        }
    }

    fn on_field_focus_lost(&mut self, field: CredentialField, context: &ComponentContext<Self>) {
        self.commit(field, context);
    }

    fn on_field_submitted(&mut self, field: CredentialField, context: &ComponentContext<Self>) {
        if matches!(self.target, Some(KeyringPageTarget::Draft)) {
            self.create_credential(context);
        } else {
            self.commit(field, context);
        }
    }

    fn on_icon_search_changed(&mut self, value: String) {
        self.icon_search = value;
    }

    fn on_icon_selected(&mut self, value: String, context: &ComponentContext<Self>) {
        self.icon = value;
        self.icon_search.clear();
        self.commit(CredentialField::Icon, context);
    }

    fn on_name_changed(&mut self, value: String) {
        self.name = value;
    }

    fn on_note_changed(&mut self, value: String) {
        self.note = value;
    }

    fn on_password_changed(&mut self, value: String) {
        self.password = value;
    }

    fn on_password_loaded(&mut self, name: String, password: Result<String, String>) {
        if matches!(&self.target, Some(KeyringPageTarget::Saved(current)) if current == &name)
            && self.password.is_empty()
        {
            match password {
                Ok(password) => {
                    self.password = password.clone();
                    self.stored_password = Some(password);
                }
                Err(error) => self.dialog = Some(KeyringPageDialog::Error(error)),
            }
        }
    }

    fn on_removed(&mut self, result: Result<(), String>) {
        self.busy = false;
        self.target = None;
        self.reload();
        if let Err(error) = result {
            self.dialog = Some(KeyringPageDialog::Error(error));
        }
    }

    fn on_saved(&mut self, result: Result<(), String>) {
        self.busy = false;
        if let Err(error) = result {
            self.target = None;
            self.dialog = Some(KeyringPageDialog::Error(error));
        }
        self.reload();
    }

    fn on_search_changed(&mut self, value: String) {
        self.search = value;
    }

    fn on_selection_changed(&mut self, name: Option<String>, context: &ComponentContext<Self>) {
        if let Some(name) = name
            && !matches!(&self.target, Some(KeyringPageTarget::Saved(current)) if current == &name)
        {
            self.select(name, context);
        }
    }

    fn on_url_changed(&mut self, value: String) {
        self.url = value;
    }

    fn on_username_changed(&mut self, value: String) {
        self.username = value;
    }

    fn reload(&mut self) {
        match keyring::all() {
            Ok(credentials) => self.credentials = credentials,
            Err(error) => self.dialog = Some(KeyringPageDialog::Error(error.to_string())),
        }
    }

    fn remove_credential(&mut self) {
        if !self.busy
            && let Some(KeyringPageTarget::Saved(name)) = &self.target
        {
            self.dialog = Some(KeyringPageDialog::Remove(name.clone()));
        }
    }

    fn select(&mut self, name: String, context: &ComponentContext<Self>) {
        if let Some(credential) = self
            .credentials
            .iter()
            .find(|credential| credential.name() == name)
            .cloned()
        {
            self.target = Some(KeyringPageTarget::Saved(name.clone()));
            self.show_fields(&credential);
            let id = credential.id().to_owned();
            context.spawn_background(move |_| {
                let password = match keyring::get(&id) {
                    Ok(credential) => Ok(credential.password().to_owned()),
                    Err(keyring::Error::NotFound) => Ok(String::new()),
                    Err(error) => Err(error.to_string()),
                };
                KeyringPageMessage::PasswordLoaded(name, password)
            });
        }
    }

    fn show_fields(&mut self, credential: &Credential) {
        self.icon = if credential.icon().is_empty() {
            "E8D7".to_owned()
        } else {
            credential.icon().to_owned()
        };
        self.icon_search.clear();
        self.name = credential.name().to_owned();
        self.note = credential.note().to_owned();
        self.password.clear();
        self.revealed = false;
        self.stored_password = None;
        self.url = credential.url().to_owned();
        self.username = credential.username().to_owned();
    }

    fn toggle_reveal(&mut self) {
        self.revealed = !self.revealed;
    }
}

impl Component for KeyringPage {
    type Input = ContentAlignment;
    type Message = KeyringPageMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        let mut this = Self::default();
        this.reload();
        this
    }

    fn update(&mut self, message: Self::Message, context: &ComponentContext<Self>) {
        match message {
            KeyringPageMessage::AddRequested => self.add_credential(),
            KeyringPageMessage::Added(result) => self.on_added(result, context),
            KeyringPageMessage::BackRequested => self.go_back(),
            KeyringPageMessage::CancelRequested => self.cancel_draft(),
            KeyringPageMessage::CreateRequested => self.create_credential(context),
            KeyringPageMessage::DialogClosed(result) => self.on_dialog_closed(result, context),
            KeyringPageMessage::FieldFocusLost(field) => self.on_field_focus_lost(field, context),
            KeyringPageMessage::FieldSubmitted(field) => self.on_field_submitted(field, context),
            KeyringPageMessage::IconSearchChanged(value) => self.on_icon_search_changed(value),
            KeyringPageMessage::IconSelected(value) => self.on_icon_selected(value, context),
            KeyringPageMessage::NameChanged(value) => self.on_name_changed(value),
            KeyringPageMessage::NoteChanged(value) => self.on_note_changed(value),
            KeyringPageMessage::PasswordChanged(value) => self.on_password_changed(value),
            KeyringPageMessage::PasswordLoaded(name, password) => {
                self.on_password_loaded(name, password)
            }
            KeyringPageMessage::RemoveRequested => self.remove_credential(),
            KeyringPageMessage::Removed(result) => self.on_removed(result),
            KeyringPageMessage::RevealToggled => self.toggle_reveal(),
            KeyringPageMessage::Saved(result) => self.on_saved(result),
            KeyringPageMessage::SearchChanged(value) => self.on_search_changed(value),
            KeyringPageMessage::SelectionChanged(name) => self.on_selection_changed(name, context),
            KeyringPageMessage::UrlChanged(value) => self.on_url_changed(value),
            KeyringPageMessage::UsernameChanged(value) => self.on_username_changed(value),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let narrow = *alignment == ContentAlignment::Vertical;
        let selected = match &self.target {
            Some(KeyringPageTarget::Saved(name)) => self
                .credentials
                .iter()
                .find(|credential| credential.name() == name),
            _ => None,
        };
        let is_draft = matches!(self.target, Some(KeyringPageTarget::Draft));
        let mut list =
            CredentialList::new()
                .locked(is_draft || self.busy)
                .search(&self.search)
                .on_add(context.message(KeyringPageMessage::AddRequested))
                .on_search_changed(context.callback(|value: Rc<str>| {
                    KeyringPageMessage::SearchChanged(value.to_string())
                }))
                .on_selection_changed(context.callback(|tag: Option<Rc<str>>| {
                    KeyringPageMessage::SelectionChanged(tag.map(|tag| tag.to_string()))
                }));
        for credential in &self.credentials {
            if credential.contains(&self.search) {
                list = list.item(
                    credential.icon(),
                    credential.name(),
                    credential.username(),
                    selected.is_some_and(|selected| selected.name() == credential.name()),
                );
            }
        }
        Grid::new()
            .rows([GridLength::Auto, GridLength::STAR])
            .row_spacing(6.0)
            .children((
                TextBlock::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .text(translation::_g("Keyring"))
                    .font_size(22.0)
                    .font_weight(FontWeight::SEMI_BOLD),
                if self.credentials.is_empty() && self.target.is_none() {
                    View::from(
                        StackPanel::new()
                            .grid_row(1)
                            .spacing(12.0)
                            .horizontal_alignment(HorizontalAlignment::Center)
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                FontIcon::new().glyph("\u{E8D7}").font_size(48.0),
                                TextBlock::new()
                                    .text(translation::_g("No Credentials"))
                                    .font_size(20.0)
                                    .horizontal_alignment(HorizontalAlignment::Center),
                                Button::new()
                                    .style(ButtonStyle::Accent)
                                    .horizontal_alignment(HorizontalAlignment::Center)
                                    .content(translation::_g("Add Credential"))
                                    .on_click(context.message(KeyringPageMessage::AddRequested)),
                            )),
                    )
                } else {
                    View::from(
                        Grid::new()
                            .grid_row(1)
                            .columns(if narrow {
                                [GridLength::STAR, GridLength::Pixel(0.0)]
                            } else {
                                [GridLength::Pixel(280.0), GridLength::STAR]
                            })
                            .column_spacing(if narrow { 0.0 } else { 16.0 })
                            .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                            .children((
                                if narrow && self.target.is_some() {
                                    View::from(Border::new())
                                } else {
                                    View::from(
                                        Border::new().grid_column(0).content(View::from(list)),
                                    )
                                },
                                if self.target.is_some() {
                                    let mut details = CredentialDetails::new()
                                        .is_draft(is_draft)
                                        .enabled(
                                            !self.busy
                                                && (is_draft || self.stored_password.is_some()),
                                        )
                                        .can_add(
                                            !self.name.trim().is_empty()
                                                && !self.password.trim().is_empty()
                                                && !self.is_name_taken()
                                                && !self.busy,
                                        )
                                        .icon(&self.icon)
                                        .icon_search(&self.icon_search)
                                        .name(&self.name)
                                        .name_taken(self.is_name_taken())
                                        .username(&self.username)
                                        .password(&self.password)
                                        .revealed(self.revealed)
                                        .url(&self.url)
                                        .note(&self.note)
                                        .on_add(
                                            context.message(KeyringPageMessage::CreateRequested),
                                        )
                                        .on_cancel(
                                            context.message(KeyringPageMessage::CancelRequested),
                                        )
                                        .on_focus_lost(
                                            context.callback(KeyringPageMessage::FieldFocusLost),
                                        )
                                        .on_submitted(
                                            context.callback(KeyringPageMessage::FieldSubmitted),
                                        )
                                        .on_icon_search_changed(context.callback(
                                            |value: Rc<str>| {
                                                KeyringPageMessage::IconSearchChanged(
                                                    value.to_string(),
                                                )
                                            },
                                        ))
                                        .on_icon_selected(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::IconSelected(value.to_string())
                                        }))
                                        .on_name_changed(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::NameChanged(value.to_string())
                                        }))
                                        .on_username_changed(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::UsernameChanged(value.to_string())
                                        }))
                                        .on_password_changed(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::PasswordChanged(value.to_string())
                                        }))
                                        .on_url_changed(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::UrlChanged(value.to_string())
                                        }))
                                        .on_note_changed(context.callback(|value: Rc<str>| {
                                            KeyringPageMessage::NoteChanged(value.to_string())
                                        }))
                                        .on_remove(
                                            context.message(KeyringPageMessage::RemoveRequested),
                                        )
                                        .on_reveal(
                                            context.message(KeyringPageMessage::RevealToggled),
                                        );
                                    if let Some(credential) = selected {
                                        details = details
                                            .created(DateTimeFormatter::date_text(
                                                credential.created_on(),
                                            ))
                                            .modified(DateTimeFormatter::date_text(
                                                credential.modified_on(),
                                            ));
                                    }
                                    if narrow {
                                        details = details.on_back(
                                            context.message(KeyringPageMessage::BackRequested),
                                        );
                                    }
                                    View::from(
                                        Border::new()
                                            .grid_column(if narrow { 0 } else { 1 })
                                            .content(View::from(details)),
                                    )
                                } else if narrow {
                                    View::from(Border::new())
                                } else {
                                    View::from(
                                        TextBlock::new()
                                            .grid_column(1)
                                            .horizontal_alignment(HorizontalAlignment::Center)
                                            .vertical_alignment(VerticalAlignment::Center)
                                            .text(translation::_g("No Credential Selected")),
                                    )
                                },
                            )),
                    )
                },
            ))
            .content_dialog(match &self.dialog {
                Some(KeyringPageDialog::Error(error)) => ErrorDialog::new()
                    .error(Some(error))
                    .on_closed(context.callback(KeyringPageMessage::DialogClosed))
                    .into(),
                Some(KeyringPageDialog::Remove(name)) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("Remove Credential?"))
                    .content(
                        TextBlock::new()
                            .text(translation::_f("“{0}” will be removed.", &[name]))
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .primary_button_text(translation::_g("Remove"))
                    .close_button_text(translation::_g("Cancel"))
                    .default_button(ContentDialogButton::Close)
                    .on_closed(context.callback(KeyringPageMessage::DialogClosed)),
                None => ContentDialog::new(),
            })
    }
}

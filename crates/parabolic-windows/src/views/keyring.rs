use crate::{
    controls::{
        error::ErrorDialog,
        icon::IconPicker,
        settings::{ContentAlignment, SettingsCard},
        status::StatusPage,
    },
    helpers::traits::{DateTimeFormatterExt, FontIconExt},
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::{iter, rc::Rc};
use windows::Globalization::DateTimeFormatting::DateTimeFormatter;
use windows_reactor::{
    Border, Button, ButtonStyle, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, FontIcon, FontWeight, Grid, GridLength, Orientation,
    PasswordBox, PasswordRevealMode, ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock,
    TextBox, TextWrapping, ThemeBrush, Thickness, TooltipExt, VerticalAlignment, View, ViewContext,
    keyed,
};

#[derive(Debug)]
enum KeyringPageDialog {
    Add,
    AddError(String),
    Edit(String),
    Error(String),
    Remove(String),
}

#[derive(Debug, Clone)]
pub enum KeyringPageMessage {
    Added(Result<(), String>),
    AddRequested,
    Changed(Result<(), String>),
    DialogClosed(ContentDialogResult),
    EditRequested(String),
    IconSearchChanged(String),
    IconSelected(String),
    NameChanged(String),
    NoteChanged(String),
    PasswordChanged(String),
    PasswordLoaded(String, Result<String, String>),
    RemoveRequested(String),
    RevealRequested,
    SearchChanged(String),
    UrlChanged(String),
    UsernameChanged(String),
}

#[derive(Debug, Default)]
pub struct KeyringPage {
    busy: bool,
    credentials: Vec<Credential>,
    dialog: Option<KeyringPageDialog>,
    icon: String,
    icon_search: String,
    name: String,
    name_taken: bool,
    note: String,
    password: String,
    revealed: bool,
    search: String,
    stored_password: Option<String>,
    url: String,
    username: String,
}

impl KeyringPage {
    fn add_credential(&mut self) {
        self.show_fields(&Credential::default());
        self.dialog = Some(KeyringPageDialog::Add);
    }

    fn confirm_credential_removal(&mut self, id: String) {
        self.dialog = Some(KeyringPageDialog::Remove(id));
    }

    fn create_credential(&mut self, result: ContentDialogResult, context: &ComponentContext<Self>) {
        if result != ContentDialogResult::Primary {
            return;
        }
        if self.is_name_taken("") {
            self.name_taken = true;
            self.dialog = Some(KeyringPageDialog::Add);
            return;
        }
        let mut credential = Credential::new(
            self.name.trim(),
            self.url.trim(),
            &self.username,
            &self.password,
        );
        credential.set_icon(&self.icon);
        credential.set_note(&self.note);
        self.busy = true;
        self.search.clear();
        context.spawn_background(move |_| {
            KeyringPageMessage::Added(keyring::save(&credential).map_err(|error| error.to_string()))
        });
    }

    fn edit_credential(&mut self, id: String, context: &ComponentContext<Self>) {
        if let Some(credential) = self
            .credentials
            .iter()
            .find(|credential| credential.id() == id)
            .cloned()
        {
            self.show_fields(&credential);
            self.dialog = Some(KeyringPageDialog::Edit(id.clone()));
            context.spawn_background(move |_| {
                let password = match keyring::get(&id) {
                    Ok(credential) => Ok(credential.password().to_owned()),
                    Err(keyring::Error::NotFound) => Ok(String::new()),
                    Err(error) => Err(error.to_string()),
                };
                KeyringPageMessage::PasswordLoaded(id, password)
            });
        }
    }

    fn is_name_taken(&self, id: &str) -> bool {
        self.credentials.iter().any(|credential| {
            credential.id() != id && keyring::names_match(credential.name(), &self.name)
        })
    }

    fn on_added(&mut self, result: Result<(), String>) {
        self.busy = false;
        self.reload();
        if let Err(error) = result {
            self.dialog = Some(KeyringPageDialog::AddError(error));
        }
    }

    fn on_changed(&mut self, result: Result<(), String>) {
        self.busy = false;
        self.reload();
        if let Err(error) = result {
            self.dialog = Some(KeyringPageDialog::Error(error));
        }
    }

    fn on_icon_search_changed(&mut self, value: String) {
        self.icon_search = value;
    }

    fn on_icon_selected(&mut self, value: String) {
        self.icon = value;
        self.icon_search.clear();
    }

    fn on_name_changed(&mut self, value: String) {
        if self.name != value {
            self.name = value;
            self.name_taken = false;
        }
    }

    fn on_note_changed(&mut self, value: String) {
        self.note = value;
    }

    fn on_password_changed(&mut self, value: String) {
        self.password = value;
    }

    fn on_password_loaded(&mut self, id: &str, password: Result<String, String>) {
        if matches!(&self.dialog, Some(KeyringPageDialog::Edit(current)) if current == id)
            && self.stored_password.is_none()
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

    fn on_search_changed(&mut self, value: String) {
        self.search = value;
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

    fn remove_credential(
        &mut self,
        id: String,
        result: ContentDialogResult,
        context: &ComponentContext<Self>,
    ) {
        if result == ContentDialogResult::Primary {
            self.busy = true;
            context.spawn_background(move |_| {
                KeyringPageMessage::Changed(keyring::remove(&id).map_err(|error| error.to_string()))
            });
        }
    }

    fn save_credential(
        &mut self,
        id: String,
        result: ContentDialogResult,
        context: &ComponentContext<Self>,
    ) {
        if result != ContentDialogResult::Primary {
            return;
        }
        if self.is_name_taken(&id) {
            self.name_taken = true;
            self.dialog = Some(KeyringPageDialog::Edit(id));
            return;
        }
        if let Some(current) = self
            .credentials
            .iter()
            .find(|credential| credential.id() == id)
        {
            let mut credential = current.clone();
            credential.set_icon(&self.icon);
            credential.set_name(self.name.trim());
            credential.set_note(&self.note);
            credential.set_url(self.url.trim());
            credential.set_username(&self.username);
            credential.set_password(&self.password);
            if credential.icon() != current.icon()
                || credential.name() != current.name()
                || credential.note() != current.note()
                || self.stored_password.as_ref() != Some(&self.password)
                || credential.url() != current.url()
                || credential.username() != current.username()
            {
                self.busy = true;
                context.spawn_background(move |_| {
                    KeyringPageMessage::Changed(
                        keyring::save(&credential).map_err(|error| error.to_string()),
                    )
                });
            }
        }
    }

    fn show_fields(&mut self, credential: &Credential) {
        self.icon = credential.icon().to_owned();
        self.icon_search.clear();
        self.name = credential.name().to_owned();
        self.name_taken = false;
        self.note = credential.note().to_owned();
        self.password.clear();
        self.revealed = false;
        self.stored_password = None;
        self.url = credential.url().to_owned();
        self.username = credential.username().to_owned();
    }

    const fn toggle_password_reveal(&mut self) {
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
            KeyringPageMessage::Added(result) => self.on_added(result),
            KeyringPageMessage::AddRequested => self.add_credential(),
            KeyringPageMessage::Changed(result) => self.on_changed(result),
            KeyringPageMessage::DialogClosed(result) => match self.dialog.take() {
                Some(KeyringPageDialog::Add) => self.create_credential(result, context),
                Some(KeyringPageDialog::AddError(_)) => self.dialog = Some(KeyringPageDialog::Add),
                Some(KeyringPageDialog::Edit(id)) => self.save_credential(id, result, context),
                Some(KeyringPageDialog::Remove(id)) => self.remove_credential(id, result, context),
                _ => {}
            },
            KeyringPageMessage::EditRequested(id) => self.edit_credential(id, context),
            KeyringPageMessage::IconSearchChanged(value) => self.on_icon_search_changed(value),
            KeyringPageMessage::IconSelected(value) => self.on_icon_selected(value),
            KeyringPageMessage::NameChanged(value) => self.on_name_changed(value),
            KeyringPageMessage::NoteChanged(value) => self.on_note_changed(value),
            KeyringPageMessage::PasswordChanged(value) => self.on_password_changed(value),
            KeyringPageMessage::PasswordLoaded(id, password) => {
                self.on_password_loaded(&id, password);
            }
            KeyringPageMessage::RemoveRequested(id) => self.confirm_credential_removal(id),
            KeyringPageMessage::RevealRequested => self.toggle_password_reveal(),
            KeyringPageMessage::SearchChanged(value) => self.on_search_changed(value),
            KeyringPageMessage::UrlChanged(value) => self.on_url_changed(value),
            KeyringPageMessage::UsernameChanged(value) => self.on_username_changed(value),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        Grid::new()
            .rows([GridLength::Auto, GridLength::Auto, GridLength::STAR])
            .children((
                TextBlock::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .text(translation::_g("Keyring"))
                    .font_size(22.0)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .text_wrapping(TextWrapping::Wrap),
                if self.credentials.is_empty() {
                    View::from(Border::new().grid_row(1))
                } else {
                    View::from(
                        Grid::new()
                            .grid_row(1)
                            .columns([GridLength::STAR, GridLength::Auto])
                            .column_spacing(8.0)
                            .margin(Thickness::new(24.0, 0.0, 24.0, 12.0))
                            .children((
                                TextBox::new()
                                    .grid_column(0)
                                    .placeholder_text(translation::_g("Search credentials\u{2026}"))
                                    .automation_name(translation::_g("Search credentials\u{2026}"))
                                    .text(&self.search)
                                    .on_text_changed(
                                        context.callback(|value: Rc<str>| KeyringPageMessage::SearchChanged(value.to_string())),
                                    ),
                                Button::new()
                                    .style(ButtonStyle::Accent)
                                    .is_enabled(!self.busy)
                                    .automation_name(translation::_g("Add Credential"))
                                    .content(
                                        StackPanel::new()
                                            .orientation(Orientation::Horizontal)
                                            .spacing(6.0)
                                            .children((
                                                FontIcon::new().glyph("\u{E710}").font_size(16.0),
                                                TextBlock::new().text(translation::_g("Add")),
                                            )),
                                    )
                                    .on_click(context.message(KeyringPageMessage::AddRequested))
                                    .grid_column(1)
                                    .tooltip(translation::_g("Add Credential")),
                            )),
                    )
                },
                {
                    let found: Vec<&Credential> = self
                        .credentials
                        .iter()
                        .filter(|credential| credential.contains(&self.search))
                        .collect();
                    if self.credentials.is_empty() {
                        View::from(
                            Border::new().grid_row(2).content(View::from(
                                StatusPage::new()
                                    .icon("\u{E8D7}")
                                    .title(translation::_g("No Credentials"))
                                    .subtitle(translation::_g(
                                        "Save usernames and passwords for sites that require you to sign in.",
                                    ))
                                    .content(
                                        Button::new()
                                            .style(ButtonStyle::Accent)
                                            .is_enabled(!self.busy)
                                            .automation_name(translation::_g("Add Credential"))
                                            .content(
                                                StackPanel::new()
                                                    .orientation(Orientation::Horizontal)
                                                    .spacing(6.0)
                                                    .children((
                                                        FontIcon::new().glyph("\u{E710}").font_size(16.0),
                                                        TextBlock::new().text(translation::_g("Add")),
                                                    )),
                                            )
                                            .on_click(context.message(KeyringPageMessage::AddRequested))
                                            .tooltip(translation::_g("Add Credential")),
                                    ),
                            )),
                        )
                    } else if found.is_empty() {
                        View::from(
                            Border::new().grid_row(2).content(View::from(
                                StatusPage::new()
                                    .icon("\u{E721}")
                                    .title(translation::_g("No Results Found")),
                            )),
                        )
                    } else {
                        View::from(
                            ScrollViewer::new()
                                .grid_row(2)
                                .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                                .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                                .content(
                                    StackPanel::new()
                                        .spacing(4.0)
                                        .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                                        .keyed_children(found.into_iter().map(|credential| {
                                            let mut description = credential.username().to_owned();
                                            if !description.is_empty() {
                                                description.push('\n');
                                            }
                                            description.push_str(&translation::_f(
                                                "Created: {0}",
                                                &[&DateTimeFormatter::date_text(credential.created_on())],
                                            ));
                                            description.push_str(" \u{00B7} ");
                                            description.push_str(&translation::_f(
                                                "Modified: {0}",
                                                &[&DateTimeFormatter::date_text(credential.modified_on())],
                                            ));
                                            keyed(
                                                credential.id(),
                                                SettingsCard::new()
                                                    .icon(
                                                        FontIcon::new()
                                                            .code_or(credential.icon(), "E8D7")
                                                            .font_size(20.0),
                                                    )
                                                    .header(credential.name())
                                                    .description(description)
                                                    .content_alignment(*alignment)
                                                    .content(
                                                        StackPanel::new()
                                                            .orientation(Orientation::Horizontal)
                                                            .spacing(8.0)
                                                            .children((
                                                                Button::new()
                                                                    .is_enabled(!self.busy)
                                                                    .automation_name(translation::_g("Edit"))
                                                                    .content(FontIcon::new().glyph("\u{E70F}").font_size(16.0))
                                                                    .on_click(context.message(KeyringPageMessage::EditRequested(
                                                                        credential.id().to_owned(),
                                                                    )))
                                                                    .tooltip(translation::_g("Edit")),
                                                                Button::new()
                                                                    .is_enabled(!self.busy)
                                                                    .automation_name(translation::_g("Remove"))
                                                                    .content(FontIcon::new().glyph("\u{E738}").font_size(16.0))
                                                                    .on_click(context.message(KeyringPageMessage::RemoveRequested(
                                                                        credential.id().to_owned(),
                                                                    )))
                                                                    .tooltip(translation::_g("Remove")),
                                                            )),
                                                    ),
                                            )
                                        })),
                                ),
                        )
                    }
                },
            ))
            .content_dialog(match self.dialog {
                Some(KeyringPageDialog::AddError(ref error) | KeyringPageDialog::Error(ref error)) => ErrorDialog::new()
                    .error(Some(error))
                    .on_closed(context.callback(KeyringPageMessage::DialogClosed))
                    .into(),
                Some(KeyringPageDialog::Add | KeyringPageDialog::Edit(_)) => {
                    let is_new = matches!(self.dialog, Some(KeyringPageDialog::Add));
                    let loading = !is_new && self.stored_password.is_none();
                    ContentDialog::new()
                        .is_open(true)
                        .title(if is_new {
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
                                        .children(
                                            [
                                                View::from(
                                                    Grid::new()
                                                        .columns([GridLength::STAR, GridLength::Auto])
                                                        .column_spacing(8.0)
                                                        .children((
                                                            TextBox::new()
                                                                .grid_column(0)
                                                                .header(format!("{0} *", translation::_g("Name")))
                                                                .placeholder_text(translation::_g("Enter a name"))
                                                                .text(&self.name)
                                                                .on_text_changed(context.callback(|value: Rc<str>| {
                                                                    KeyringPageMessage::NameChanged(value.to_string())
                                                                })),
                                                            Border::new()
                                                                .grid_column(1)
                                                                .vertical_alignment(VerticalAlignment::Bottom)
                                                                .content(View::from(
                                                                    IconPicker::new()
                                                                        .default_icon("E8D7")
                                                                        .icon(&self.icon)
                                                                        .search(&self.icon_search)
                                                                        .on_search_changed(context.callback(|value: Rc<str>| {
                                                                            KeyringPageMessage::IconSearchChanged(value.to_string())
                                                                        }))
                                                                        .on_icon_selected(context.callback(|value: Rc<str>| {
                                                                            KeyringPageMessage::IconSelected(value.to_string())
                                                                        })),
                                                                )),
                                                        )),
                                                ),
                                                View::from(
                                                    TextBox::new()
                                                        .header(translation::_g("Username"))
                                                        .placeholder_text(translation::_g("Enter a username"))
                                                        .text(&self.username)
                                                        .on_text_changed(context.callback(|value: Rc<str>| {
                                                            KeyringPageMessage::UsernameChanged(value.to_string())
                                                        })),
                                                ),
                                                View::from(
                                                    Grid::new()
                                                        .columns([GridLength::STAR, GridLength::Auto])
                                                        .column_spacing(if is_new { 0.0 } else { 8.0 })
                                                        .children(
                                                            iter::once(View::from(
                                                                PasswordBox::new()
                                                                    .header(format!("{0} *", translation::_g("Password")))
                                                                    .placeholder_text(translation::_g("Enter a password"))
                                                                    .is_enabled(!loading)
                                                                    .password(&self.password)
                                                                    .password_reveal_mode(if is_new {
                                                                        PasswordRevealMode::Peek
                                                                    } else if self.revealed {
                                                                        PasswordRevealMode::Visible
                                                                    } else {
                                                                        PasswordRevealMode::Hidden
                                                                    })
                                                                    .on_password_changed(context.callback(|value: Rc<str>| {
                                                                        KeyringPageMessage::PasswordChanged(value.to_string())
                                                                    })),
                                                            ))
                                                            .chain((!is_new).then(|| {
                                                                let label = if self.revealed {
                                                                    translation::_g("Hide Password")
                                                                } else {
                                                                    translation::_g("Show Password")
                                                                };
                                                                View::from(
                                                                    Border::new()
                                                                        .grid_column(1)
                                                                        .vertical_alignment(VerticalAlignment::Bottom)
                                                                        .content(
                                                                            Button::new()
                                                                                .width(32.0)
                                                                                .height(32.0)
                                                                                .padding(0.0)
                                                                                .is_enabled(!loading)
                                                                                .automation_name(&label)
                                                                                .content(
                                                                                    FontIcon::new()
                                                                                        .glyph(if self.revealed {
                                                                                            "\u{ED1A}"
                                                                                        } else {
                                                                                            "\u{E7B3}"
                                                                                        })
                                                                                        .font_size(16.0),
                                                                                )
                                                                                .on_click(
                                                                                    context.message(KeyringPageMessage::RevealRequested),
                                                                                )
                                                                                .tooltip(label),
                                                                        ),
                                                                )
                                                            }))
                                                            .collect::<Vec<View>>(),
                                                        ),
                                                ),
                                                View::from(
                                                    TextBox::new()
                                                        .header(translation::_g("URL"))
                                                        .placeholder_text(translation::_g("https://example.com"))
                                                        .text(&self.url)
                                                        .on_text_changed(
                                                            context.callback(|value: Rc<str>| {
                                                                KeyringPageMessage::UrlChanged(value.to_string())
                                                            }),
                                                        ),
                                                ),
                                                View::from(
                                                    TextBox::new()
                                                        .header(translation::_g("Note"))
                                                        .placeholder_text(translation::_g("Enter a note"))
                                                        .accepts_return(true)
                                                        .text_wrapping(TextWrapping::Wrap)
                                                        .height(96.0)
                                                        .text(&self.note)
                                                        .on_text_changed(
                                                            context.callback(|value: Rc<str>| {
                                                                KeyringPageMessage::NoteChanged(value.to_string())
                                                            }),
                                                        ),
                                                ),
                                            ]
                                            .into_iter()
                                            .chain(self.name_taken.then(|| {
                                                View::from(
                                                    TextBlock::new()
                                                        .text(translation::_g(
                                                            "A credential with that name already exists.",
                                                        ))
                                                        .font_size(12.0)
                                                        .foreground(ThemeBrush::SystemCritical)
                                                        .text_wrapping(TextWrapping::Wrap),
                                                )
                                            }))
                                            .collect::<Vec<View>>(),
                                        ),
                                ),
                        )
                        .is_primary_button_enabled(!loading && !self.name.trim().is_empty() && !self.password.trim().is_empty())
                        .primary_button_text(if is_new {
                            translation::_g("Add")
                        } else {
                            translation::_g("Save")
                        })
                        .close_button_text(translation::_g("Cancel"))
                        .default_button(ContentDialogButton::Primary)
                        .on_closed(context.callback(KeyringPageMessage::DialogClosed))
                }
                Some(KeyringPageDialog::Remove(ref id)) => ContentDialog::new()
                    .is_open(true)
                    .title(translation::_g("Remove Credential?"))
                    .content(
                        TextBlock::new()
                            .text(translation::_f(
                                "\u{201C}{0}\u{201D} will be removed.",
                                &[&self
                                    .credentials
                                    .iter()
                                    .find(|credential| credential.id() == id)
                                    .map_or("", Credential::name)],
                            ))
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

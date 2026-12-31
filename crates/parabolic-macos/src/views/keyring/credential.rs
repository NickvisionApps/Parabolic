use crate::{
    controls::{error::ErrorAlert, icon::IconPicker},
    helpers::traits::{DispatchQueueExt, NSDateFormatterExt, NSImageExt},
    views::keyring::KeyringViewController,
};
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAccessibility, NSBorderType, NSButton, NSColor, NSControlTextEditingDelegate, NSFont,
    NSGridCellPlacement, NSGridRow, NSGridRowAlignment, NSGridView, NSImage, NSSecureTextField,
    NSStackView, NSTextDelegate, NSTextField, NSTextFieldDelegate, NSTextView, NSTextViewDelegate,
    NSView, NSViewController,
};
use objc2_foundation::{
    NSArray, NSDateFormatter, NSNotification, NSObjectProtocol, NSString, ns_string,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::cell::{Cell, OnceCell, RefCell};

#[derive(Debug, Default)]
pub struct Ivars {
    closing: Cell<bool>,
    created_label: OnceCell<Retained<NSTextField>>,
    credential: RefCell<Option<Credential>>,
    date_rows: OnceCell<[Retained<NSGridRow>; 2]>,
    draft: Cell<bool>,
    error_row: OnceCell<Retained<NSGridRow>>,
    icon_picker: OnceCell<Retained<IconPicker>>,
    modified_label: OnceCell<Retained<NSTextField>>,
    name_field: OnceCell<Retained<NSTextField>>,
    note_view: OnceCell<Retained<NSTextView>>,
    password_field: OnceCell<Retained<NSSecureTextField>>,
    plain_password_field: OnceCell<Retained<NSTextField>>,
    reveal_button: OnceCell<Retained<NSButton>>,
    saving: Cell<bool>,
    taken_names: RefCell<Vec<String>>,
    url_field: OnceCell<Retained<NSTextField>>,
    username_field: OnceCell<Retained<NSTextField>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct CredentialViewController;

    unsafe impl NSObjectProtocol for CredentialViewController {}

    unsafe impl NSControlTextEditingDelegate for CredentialViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn on_control_text_did_change(&self, notification: &NSNotification) {
            if let Some(password_field) = self.ivars().password_field.get()
                && let Some(plain_password_field) = self.ivars().plain_password_field.get()
                && let Some(field) = notification
                    .object()
                    .and_then(|object| object.downcast::<NSTextField>().ok())
            {
                if *field == ***password_field {
                    plain_password_field.setStringValue(&field.stringValue());
                } else if *field == **plain_password_field {
                    password_field.setStringValue(&field.stringValue());
                }
                if self.is_draft()
                    && self.ivars().name_field.get() == Some(&field)
                    && let Some(keyring_view_controller) = self
                        .parentViewController()
                        .as_ref()
                        .and_then(|parent| parent.downcast_ref::<KeyringViewController>())
                {
                    keyring_view_controller.reload_table();
                }
            }
            let current = self.ivars().credential.borrow().clone();
            if let Some(current) = current
                && let Some(name_field) = self.ivars().name_field.get()
                && let Some(url_field) = self.ivars().url_field.get()
                && let Some(username_field) = self.ivars().username_field.get()
            {
                let mut credential = current.clone();
                let name = name_field.stringValue().to_string().trim().to_owned();
                if !name.is_empty()
                    && !self
                        .ivars()
                        .taken_names
                        .borrow()
                        .contains(&name.to_lowercase())
                {
                    credential.set_name(name);
                }
                credential.set_url(url_field.stringValue().to_string().trim());
                credential.set_username(username_field.stringValue().to_string());
                if credential.name() != current.name()
                    || credential.url() != current.url()
                    || credential.username() != current.username()
                {
                    self.save(credential);
                }
            }
            self.validate();
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn on_control_text_did_end_editing(&self, notification: &NSNotification) {
            if let Some(name_field) = self.ivars().name_field.get()
                && let Some(password_field) = self.ivars().password_field.get()
                && let Some(plain_password_field) = self.ivars().plain_password_field.get()
                && let Some(field) = notification
                    .object()
                    .and_then(|object| object.downcast::<NSTextField>().ok())
            {
                let current = self.ivars().credential.borrow().clone();
                if let Some(current) = current {
                    let value = field.stringValue().to_string();
                    if field == *name_field {
                        if value.trim().is_empty() {
                            name_field.setStringValue(&NSString::from_str(current.name()));
                        }
                    } else if *field == ***password_field || field == *plain_password_field {
                        if value.trim().is_empty() {
                            password_field.setStringValue(&NSString::from_str(current.password()));
                            plain_password_field
                                .setStringValue(&NSString::from_str(current.password()));
                        } else if password_field.isEnabled() && value != current.password() {
                            let mut credential = current.clone();
                            credential.set_password(value);
                            self.save_password(credential);
                        }
                    }
                } else {
                    self.save_draft();
                }
            }
        }
    }

    unsafe impl NSTextFieldDelegate for CredentialViewController {}

    unsafe impl NSTextDelegate for CredentialViewController {
        #[unsafe(method(textDidEndEditing:))]
        fn on_text_did_end_editing(&self, _notification: &NSNotification) {
            self.save_draft();
        }

        #[unsafe(method(textDidChange:))]
        fn on_text_did_change(&self, _notification: &NSNotification) {
            let current = self.ivars().credential.borrow().clone();
            if let Some(current) = current
                && let Some(note_view) = self.ivars().note_view.get()
            {
                let note = note_view.string().to_string();
                if note != current.note() {
                    let mut credential = current.clone();
                    credential.set_note(note);
                    self.save(credential);
                }
            }
            self.validate();
        }
    }

    unsafe impl NSTextViewDelegate for CredentialViewController {}

    impl CredentialViewController {
        #[unsafe(method(iconSelected:))]
        fn on_icon_selected(&self, sender: &IconPicker) {
            let current = self.ivars().credential.borrow().clone();
            if let Some(current) = current {
                let mut credential = current.clone();
                credential.set_icon(sender.icon_name());
                self.save(credential);
            } else {
                if let Some(keyring_view_controller) = self
                    .parentViewController()
                    .as_ref()
                    .and_then(|parent| parent.downcast_ref::<KeyringViewController>())
                {
                    keyring_view_controller.reload_table();
                }
                self.save_draft();
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            let icon_picker = IconPicker::new("key", self.mtm());
            let [name_field, plain_password_field, url_field, username_field] = [(); 4].map(|_| {
                let field = NSTextField::textFieldWithString(ns_string!(""), self.mtm());
                unsafe { field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                field
            });
            for field in [&name_field, &url_field, &username_field] {
                field
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
            }
            let password_field = NSSecureTextField::new(self.mtm());
            unsafe { password_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
            for field in [&*password_field as &NSTextField, &plain_password_field] {
                field
                    .widthAnchor()
                    .constraintEqualToConstant(214.0)
                    .setActive(true);
                field.setAccessibilityRequired(true);
                field.setPlaceholderString(Some(&NSString::from_str(&translation::_g("Required"))));
            }
            name_field.setAccessibilityRequired(true);
            name_field
                .setPlaceholderString(Some(&NSString::from_str(&translation::_g("Required"))));
            url_field.setPlaceholderString(Some(&NSString::from_str(&translation::_g(
                "https://example.com",
            ))));
            username_field
                .setPlaceholderString(Some(&NSString::from_str(&translation::_g("Optional"))));
            plain_password_field.setHidden(true);
            let reveal_button = unsafe {
                NSButton::buttonWithImage_target_action(
                    &NSImage::symbol_or("eye", "key", &translation::_g("Show Password")),
                    Some(target),
                    Some(sel!(togglePassword:)),
                    self.mtm(),
                )
            };
            reveal_button.setBordered(false);
            let password_row = NSStackView::stackViewWithViews(
                &NSArray::from_slice(&[
                    &*password_field as &NSView,
                    &plain_password_field,
                    &reveal_button,
                ]),
                self.mtm(),
            );
            let note_scroll_view = NSTextView::scrollableTextView(self.mtm());
            note_scroll_view.setBorderType(NSBorderType::BezelBorder);
            note_scroll_view
                .widthAnchor()
                .constraintEqualToConstant(250.0)
                .setActive(true);
            note_scroll_view
                .heightAnchor()
                .constraintEqualToConstant(72.0)
                .setActive(true);
            let [created_label, modified_label] =
                [(); 2].map(|_| NSTextField::labelWithString(ns_string!(""), self.mtm()));
            let error_label = NSTextField::wrappingLabelWithString(
                &NSString::from_str(&translation::_g(
                    "A credential with that name already exists.",
                )),
                self.mtm(),
            );
            error_label.setFont(Some(&NSFont::systemFontOfSize(
                NSFont::smallSystemFontSize(),
            )));
            error_label.setPreferredMaxLayoutWidth(250.0);
            error_label.setSelectable(false);
            error_label.setTextColor(Some(&NSColor::systemRedColor()));
            let grid_view = NSGridView::gridViewWithViews(
                &NSArray::from_retained_slice(
                    &[
                        (translation::_g("Name:"), &*name_field as &NSView),
                        (translation::_g("Icon:"), &icon_picker),
                        (translation::_g("User Name:"), &username_field),
                        (translation::_g("Password:"), &password_row),
                        (translation::_g("URL:"), &url_field),
                        (translation::_g("Note:"), &note_scroll_view),
                        (translation::_g("Created:"), &created_label),
                        (translation::_g("Modified:"), &modified_label),
                        (String::new(), &error_label),
                    ]
                    .map(|(title, control)| {
                        let title_label =
                            NSTextField::labelWithString(&NSString::from_str(&title), self.mtm());
                        title_label.setTextColor(Some(&NSColor::secondaryLabelColor()));
                        NSArray::from_slice(&[&*title_label as &NSView, control])
                    }),
                ),
                self.mtm(),
            );
            grid_view
                .columnAtIndex(0)
                .setXPlacement(NSGridCellPlacement::Trailing);
            grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
            grid_view.setRowSpacing(10.0);
            grid_view
                .rowAtIndex(1)
                .setRowAlignment(NSGridRowAlignment::None);
            grid_view
                .rowAtIndex(1)
                .setYPlacement(NSGridCellPlacement::Center);
            grid_view
                .rowAtIndex(5)
                .setRowAlignment(NSGridRowAlignment::None);
            grid_view
                .rowAtIndex(5)
                .setYPlacement(NSGridCellPlacement::Top);
            let view = NSView::new(self.mtm());
            grid_view.setTranslatesAutoresizingMaskIntoConstraints(false);
            view.addSubview(&grid_view);
            for constraint in [
                grid_view
                    .topAnchor()
                    .constraintEqualToAnchor(&view.topAnchor()),
                grid_view
                    .bottomAnchor()
                    .constraintEqualToAnchor(&view.bottomAnchor()),
                grid_view
                    .leadingAnchor()
                    .constraintEqualToAnchor(&view.leadingAnchor()),
                grid_view
                    .trailingAnchor()
                    .constraintEqualToAnchor(&view.trailingAnchor()),
            ] {
                constraint.setActive(true);
            }
            if let Some(note_view) = note_scroll_view
                .documentView()
                .and_then(|document_view| document_view.downcast::<NSTextView>().ok())
            {
                note_view.setRichText(false);
                note_view.setDelegate(Some(ProtocolObject::from_ref(self)));
                self.ivars().note_view.get_or_init(|| note_view);
            }
            self.ivars().created_label.get_or_init(|| created_label);
            self.ivars()
                .date_rows
                .get_or_init(|| [grid_view.rowAtIndex(6), grid_view.rowAtIndex(7)]);
            self.ivars()
                .error_row
                .get_or_init(|| grid_view.rowAtIndex(8));
            self.ivars().icon_picker.get_or_init(|| icon_picker);
            self.ivars().modified_label.get_or_init(|| modified_label);
            self.ivars().name_field.get_or_init(|| name_field);
            self.ivars().password_field.get_or_init(|| password_field);
            self.ivars()
                .plain_password_field
                .get_or_init(|| plain_password_field);
            self.ivars().reveal_button.get_or_init(|| reveal_button);
            self.ivars().url_field.get_or_init(|| url_field);
            self.ivars().username_field.get_or_init(|| username_field);
            self.setView(&view);
        }

        #[unsafe(method(togglePassword:))]
        fn toggle_password(&self, _sender: &NSButton) {
            if let Some(password_field) = self.ivars().password_field.get()
                && let Some(plain_password_field) = self.ivars().plain_password_field.get()
                && let Some(reveal_button) = self.ivars().reveal_button.get()
            {
                let reveal = plain_password_field.isHidden();
                plain_password_field.setHidden(!reveal);
                password_field.setHidden(reveal);
                if reveal {
                    reveal_button.setImage(Some(&NSImage::symbol_or(
                        "eye.slash",
                        "key",
                        &translation::_g("Hide Password"),
                    )));
                } else {
                    reveal_button.setImage(Some(&NSImage::symbol_or(
                        "eye",
                        "key",
                        &translation::_g("Show Password"),
                    )));
                }
            }
        }
    }
);

impl CredentialViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }

    pub fn close_after_save(&self) {
        self.ivars().closing.set(true);
    }

    pub fn discard_draft(&self) {
        self.ivars().draft.set(false);
    }

    pub fn draft_name(&self) -> Option<String> {
        self.ivars()
            .name_field
            .get()
            .map(|field| field.stringValue().to_string().trim().to_owned())
            .filter(|name| !name.is_empty() && self.is_draft())
    }

    pub fn icon_name(&self) -> Option<String> {
        self.ivars()
            .icon_picker
            .get()
            .map(|icon_picker| icon_picker.icon_name())
    }

    pub fn is_draft(&self) -> bool {
        self.ivars().draft.get()
    }

    pub fn is_saving(&self) -> bool {
        self.ivars().saving.get()
    }

    fn save(&self, credential: Credential) {
        let mut written = credential.clone();
        written.set_password("");
        let parent = self.parentViewController();
        let keyring_view_controller = parent
            .as_ref()
            .and_then(|parent| parent.downcast_ref::<KeyringViewController>());
        match keyring::update(&written) {
            Ok(()) => {
                let name = credential.name().to_owned();
                *self.ivars().credential.borrow_mut() = Some(credential);
                if let Some(keyring_view_controller) = keyring_view_controller {
                    keyring_view_controller.show_saved(name, false);
                }
            }
            Err(error) => {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
                if let Some(keyring_view_controller) = keyring_view_controller {
                    *self.ivars().credential.borrow_mut() = None;
                    keyring_view_controller.reload();
                }
            }
        }
    }

    fn save_draft(&self) {
        if self.is_draft()
            && let Some(icon_picker) = self.ivars().icon_picker.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(note_view) = self.ivars().note_view.get()
            && let Some(password_field) = self.ivars().password_field.get()
            && let Some(url_field) = self.ivars().url_field.get()
            && let Some(username_field) = self.ivars().username_field.get()
        {
            let name = name_field.stringValue().to_string().trim().to_owned();
            let password = password_field.stringValue().to_string();
            if !name.is_empty()
                && !password.trim().is_empty()
                && !self
                    .ivars()
                    .taken_names
                    .borrow()
                    .contains(&name.to_lowercase())
            {
                let mut credential = Credential::new(
                    name,
                    url_field.stringValue().to_string().trim(),
                    username_field.stringValue().to_string(),
                    password,
                );
                credential.set_icon(icon_picker.icon_name());
                credential.set_note(note_view.string().to_string());
                self.save_password(credential);
            }
        }
    }

    fn save_password(&self, credential: Credential) {
        if !self.is_saving() {
            let added = self.is_draft();
            if !added {
                *self.ivars().credential.borrow_mut() = Some(credential.clone());
            }
            self.ivars().closing.set(false);
            self.ivars().saving.set(true);
            if let Some(keyring_view_controller) = self
                .parentViewController()
                .as_ref()
                .and_then(|parent| parent.downcast_ref::<KeyringViewController>())
            {
                keyring_view_controller.set_busy(true);
            }
            let this = MainThreadBound::new(self.retain(), self.mtm());
            DispatchQueue::main().exec_async(move || {
                if let Some(mtm) = MainThreadMarker::new() {
                    let this = this.into_inner(mtm);
                    let focused_field = [
                        this.ivars()
                            .password_field
                            .get()
                            .map(|field| field.retain().into_super()),
                        this.ivars().plain_password_field.get().cloned(),
                        this.ivars().name_field.get().cloned(),
                        this.ivars().url_field.get().cloned(),
                        this.ivars().username_field.get().cloned(),
                    ]
                    .into_iter()
                    .flatten()
                    .find(|field| field.currentEditor().is_some());
                    this.set_enabled(false);
                    DispatchQueue::run_blocking(
                        move || {
                            if added {
                                (keyring::add(&credential), credential)
                            } else {
                                (keyring::update(&credential), credential)
                            }
                        },
                        move |(result, credential), mtm| {
                            this.set_enabled(true);
                            this.ivars().saving.set(false);
                            let parent = this.parentViewController();
                            let keyring_view_controller = parent
                                .as_ref()
                                .and_then(|parent| parent.downcast_ref::<KeyringViewController>());
                            if let Some(keyring_view_controller) = keyring_view_controller {
                                keyring_view_controller.set_busy(false);
                            }
                            match result {
                                Ok(()) => {
                                    if this.ivars().closing.get()
                                        && let Some(sheet) = this.view().window()
                                        && let Some(window) = sheet.sheetParent()
                                    {
                                        window.endSheet(&sheet);
                                    } else {
                                        let name = credential.name().to_owned();
                                        this.ivars().draft.set(false);
                                        *this.ivars().credential.borrow_mut() = Some(credential);
                                        if let Some(keyring_view_controller) =
                                            keyring_view_controller
                                        {
                                            keyring_view_controller.show_saved(name, added);
                                        }
                                    }
                                }
                                Err(error) => {
                                    ErrorAlert::new(&error, mtm)
                                        .run(this.view().window().as_deref());
                                    if let Some(keyring_view_controller) = keyring_view_controller {
                                        if added {
                                            keyring_view_controller.reload_table();
                                            this.validate();
                                        } else {
                                            *this.ivars().credential.borrow_mut() = None;
                                            keyring_view_controller.reload();
                                        }
                                    }
                                }
                            }
                            if let Some(field) = focused_field
                                && let Some(window) = this.view().window()
                            {
                                window.makeFirstResponder(Some(&field));
                            }
                        },
                        mtm,
                    );
                }
            });
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        if let Some(icon_picker) = self.ivars().icon_picker.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(note_view) = self.ivars().note_view.get()
            && let Some(password_field) = self.ivars().password_field.get()
            && let Some(plain_password_field) = self.ivars().plain_password_field.get()
            && let Some(reveal_button) = self.ivars().reveal_button.get()
            && let Some(url_field) = self.ivars().url_field.get()
            && let Some(username_field) = self.ivars().username_field.get()
        {
            icon_picker.setEnabled(enabled);
            name_field.setEnabled(enabled);
            note_view.setEditable(enabled);
            note_view.setSelectable(enabled);
            password_field.setEnabled(enabled);
            plain_password_field.setEnabled(enabled);
            reveal_button.setEnabled(enabled);
            url_field.setEnabled(enabled);
            username_field.setEnabled(enabled);
        }
    }

    pub fn show_credential(&self, credential: Option<&Credential>, taken_names: Vec<String>) {
        if let Some(created_label) = self.ivars().created_label.get()
            && let Some(date_rows) = self.ivars().date_rows.get()
            && let Some(modified_label) = self.ivars().modified_label.get()
            && let Some(password_field) = self.ivars().password_field.get()
            && let Some(plain_password_field) = self.ivars().plain_password_field.get()
        {
            let is_current =
                !self.is_draft() && self.ivars().credential.borrow().as_ref() == credential;
            let password = self
                .ivars()
                .credential
                .borrow()
                .as_ref()
                .filter(|_| is_current)
                .map(|current| current.password().to_owned());
            self.ivars().draft.set(false);
            *self.ivars().taken_names.borrow_mut() = taken_names;
            let Some(credential) = credential else {
                *self.ivars().credential.borrow_mut() = None;
                for row in date_rows {
                    row.setHidden(true);
                }
                self.show_fields(&Credential::default());
                self.set_enabled(false);
                return;
            };
            let mut shown = credential.clone();
            shown.set_password(password.unwrap_or_default());
            *self.ivars().credential.borrow_mut() = Some(shown);
            for row in date_rows {
                row.setHidden(false);
            }
            created_label.setStringValue(&NSDateFormatter::date_text(credential.created_on()));
            modified_label.setStringValue(&NSDateFormatter::date_text(credential.modified_on()));
            if is_current {
                self.validate();
                return;
            }
            self.show_fields(credential);
            self.set_enabled(true);
            password_field.setEnabled(false);
            plain_password_field.setEnabled(false);
            let id = credential.id().to_owned();
            let loaded_id = id.clone();
            let this = self.retain();
            DispatchQueue::run_blocking(
                move || match keyring::get(&id) {
                    Ok(credential) => Ok(credential.password().to_owned()),
                    Err(keyring::Error::NotFound) => Ok(String::new()),
                    Err(error) => Err(error),
                },
                move |result, mtm| {
                    if this
                        .ivars()
                        .credential
                        .borrow()
                        .as_ref()
                        .is_some_and(|current| current.id() == loaded_id)
                        && let Some(password_field) = this.ivars().password_field.get()
                        && let Some(plain_password_field) = this.ivars().plain_password_field.get()
                        && password_field.stringValue().is_empty()
                    {
                        match result {
                            Ok(password) => {
                                password_field.setStringValue(&NSString::from_str(&password));
                                plain_password_field.setStringValue(&NSString::from_str(&password));
                                if let Some(current) = this.ivars().credential.borrow_mut().as_mut()
                                {
                                    current.set_password(password);
                                }
                                password_field.setEnabled(true);
                                plain_password_field.setEnabled(true);
                            }
                            Err(error) => {
                                ErrorAlert::new(&error, mtm).run(this.view().window().as_deref());
                            }
                        }
                    }
                },
                self.mtm(),
            );
        }
    }

    pub fn show_draft(&self, taken_names: Vec<String>) {
        if let Some(date_rows) = self.ivars().date_rows.get()
            && let Some(name_field) = self.ivars().name_field.get()
        {
            self.ivars().draft.set(true);
            *self.ivars().credential.borrow_mut() = None;
            *self.ivars().taken_names.borrow_mut() = taken_names;
            for row in date_rows {
                row.setHidden(true);
            }
            self.show_fields(&Credential::default());
            self.set_enabled(true);
            if let Some(window) = self.view().window() {
                window.makeFirstResponder(Some(name_field));
            }
        }
    }

    fn show_fields(&self, credential: &Credential) {
        if let Some(icon_picker) = self.ivars().icon_picker.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(note_view) = self.ivars().note_view.get()
            && let Some(password_field) = self.ivars().password_field.get()
            && let Some(plain_password_field) = self.ivars().plain_password_field.get()
            && let Some(reveal_button) = self.ivars().reveal_button.get()
            && let Some(url_field) = self.ivars().url_field.get()
            && let Some(username_field) = self.ivars().username_field.get()
        {
            icon_picker.set_icon_name(credential.icon());
            name_field.setStringValue(&NSString::from_str(credential.name()));
            note_view.setString(&NSString::from_str(credential.note()));
            password_field.setStringValue(ns_string!(""));
            plain_password_field.setStringValue(ns_string!(""));
            password_field.setHidden(false);
            plain_password_field.setHidden(true);
            reveal_button.setImage(Some(&NSImage::symbol_or(
                "eye",
                "key",
                &translation::_g("Show Password"),
            )));
            url_field.setStringValue(&NSString::from_str(credential.url()));
            username_field.setStringValue(&NSString::from_str(credential.username()));
            self.validate();
        }
    }

    fn validate(&self) {
        if let Some(error_row) = self.ivars().error_row.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(note_view) = self.ivars().note_view.get()
            && let Some(password_field) = self.ivars().password_field.get()
            && let Some(url_field) = self.ivars().url_field.get()
            && let Some(username_field) = self.ivars().username_field.get()
        {
            let name = name_field.stringValue().to_string().trim().to_lowercase();
            let name_taken = self.ivars().taken_names.borrow().contains(&name);
            let password = password_field.stringValue().to_string();
            error_row.setHidden(!name_taken);
            if let Some(keyring_view_controller) = self
                .parentViewController()
                .as_ref()
                .and_then(|parent| parent.downcast_ref::<KeyringViewController>())
            {
                keyring_view_controller.set_done_enabled(
                    !self.is_draft()
                        || (!name.is_empty() && !name_taken && !password.trim().is_empty())
                        || (name.is_empty()
                            && password.trim().is_empty()
                            && note_view.string().to_string().trim().is_empty()
                            && url_field.stringValue().to_string().trim().is_empty()
                            && username_field.stringValue().to_string().trim().is_empty()),
                );
            }
        }
    }
}

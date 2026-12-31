use crate::{
    controls::{error::ErrorAlert, icon::IconPicker},
    helpers::traits::{DispatchQueueExt, NSControlExt, NSDateFormatterExt, NSImageExt},
};
use block2::RcBlock;
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAccessibility, NSAlert, NSAlertFirstButtonReturn, NSBorderType, NSBox, NSButton, NSColor,
    NSControlTextEditingDelegate, NSFont, NSGridCellPlacement, NSGridRow, NSGridRowAlignment,
    NSGridView, NSImage, NSImageView, NSLayoutAttribute, NSLayoutConstraintOrientation,
    NSLayoutPriorityDefaultLow, NSLineBreakMode, NSScrollView, NSSearchField, NSSecureTextField,
    NSSegmentSwitchTracking, NSSegmentedControl, NSStackView, NSTableCellView, NSTableColumn,
    NSTableView, NSTableViewDataSource, NSTableViewDelegate, NSTextDelegate, NSTextField,
    NSTextFieldDelegate, NSTextView, NSTextViewDelegate, NSTitlePosition,
    NSUserInterfaceLayoutOrientation, NSView, NSViewController,
};
use objc2_foundation::{
    NSArray, NSDateFormatter, NSIndexSet, NSNotification, NSObjectProtocol, NSString, ns_string,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::cell::{Cell, OnceCell, RefCell};

#[derive(Debug, Default)]
struct CredentialViewControllerIvars {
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

#[derive(Debug, Default)]
pub struct Ivars {
    credential_view_controller: OnceCell<Retained<CredentialViewController>>,
    credentials: RefCell<Vec<Credential>>,
    done_button: OnceCell<Retained<NSButton>>,
    list_control: OnceCell<Retained<NSSegmentedControl>>,
    no_results_label: OnceCell<Retained<NSTextField>>,
    reloading: Cell<bool>,
    search_field: OnceCell<Retained<NSSearchField>>,
    selected: RefCell<Option<String>>,
    table_view: OnceCell<Retained<NSTableView>>,
    visible: RefCell<Vec<usize>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = CredentialViewControllerIvars]
    #[derive(Debug)]
    struct CredentialViewController;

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

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct KeyringViewController;

    unsafe impl NSObjectProtocol for KeyringViewController {}

    unsafe impl NSControlTextEditingDelegate for KeyringViewController {}

    unsafe impl NSTableViewDataSource for KeyringViewController {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn number_of_rows(&self, _table_view: &NSTableView) -> isize {
            self.ivars().visible.borrow().len() as isize
                + self
                    .ivars()
                    .credential_view_controller
                    .get()
                    .is_some_and(|controller| controller.is_draft()) as isize
        }
    }

    unsafe impl NSTableViewDelegate for KeyringViewController {
        #[unsafe(method(tableViewSelectionDidChange:))]
        fn on_selection_did_change(&self, _notification: &NSNotification) {
            if !self.ivars().reloading.get()
                && let Some(table_view) = self.ivars().table_view.get()
            {
                let name = self
                    .ivars()
                    .visible
                    .borrow()
                    .get(table_view.selectedRow() as usize)
                    .and_then(|index| {
                        self.ivars()
                            .credentials
                            .borrow()
                            .get(*index)
                            .map(|credential| credential.name().to_owned())
                    });
                let leaves_draft = name.is_some()
                    && self
                        .ivars()
                        .credential_view_controller
                        .get()
                        .is_some_and(|controller| controller.is_draft());
                *self.ivars().selected.borrow_mut() = name;
                self.show_details();
                if leaves_draft {
                    self.reload_table();
                }
            }
        }

        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn view_for_row(
            &self,
            _table_view: &NSTableView,
            _column: Option<&NSTableColumn>,
            row: isize,
        ) -> Option<Retained<NSView>> {
            let credentials = self.ivars().credentials.borrow();
            let controller = self.ivars().credential_view_controller.get();
            let mut draft = Credential::default();
            if let Some(icon_name) = controller.and_then(|controller| controller.icon_name()) {
                draft.set_icon(icon_name);
            }
            let is_draft_row = row as usize == self.ivars().visible.borrow().len()
                && controller.is_some_and(|controller| controller.is_draft());
            if let Some(credential) = self
                .ivars()
                .visible
                .borrow()
                .get(row as usize)
                .and_then(|index| credentials.get(*index))
                .or_else(|| is_draft_row.then_some(&draft))
            {
                let image_view = NSImageView::imageViewWithImage(
                    &NSImage::symbol_or(credential.icon(), "key", &translation::_g("Icon")),
                    self.mtm(),
                );
                let name_label = NSTextField::labelWithString(
                    &NSString::from_str(&if is_draft_row {
                        controller
                            .and_then(|controller| controller.draft_name())
                            .unwrap_or_else(|| translation::_g("New Credential"))
                    } else {
                        credential.name().to_owned()
                    }),
                    self.mtm(),
                );
                name_label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
                name_label.setContentCompressionResistancePriority_forOrientation(
                    NSLayoutPriorityDefaultLow,
                    NSLayoutConstraintOrientation::Horizontal,
                );
                let labels = NSStackView::stackViewWithViews(
                    &NSArray::from_slice(&[&*name_label as &NSView]),
                    self.mtm(),
                );
                labels.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
                labels.setAlignment(NSLayoutAttribute::Leading);
                labels.setSpacing(1.0);
                if !credential.username().is_empty() {
                    let username_label = NSTextField::labelWithString(
                        &NSString::from_str(credential.username()),
                        self.mtm(),
                    );
                    username_label.setFont(Some(&NSFont::systemFontOfSize(
                        NSFont::smallSystemFontSize(),
                    )));
                    username_label.setTextColor(Some(&NSColor::secondaryLabelColor()));
                    username_label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
                    username_label.setContentCompressionResistancePriority_forOrientation(
                        NSLayoutPriorityDefaultLow,
                        NSLayoutConstraintOrientation::Horizontal,
                    );
                    labels.addArrangedSubview(&username_label);
                }
                let cell = NSTableCellView::new(self.mtm());
                for subview in [&*image_view as &NSView, &labels] {
                    subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                    cell.addSubview(subview);
                }
                unsafe { cell.setImageView(Some(&image_view)) };
                unsafe { cell.setTextField(Some(&name_label)) };
                for constraint in [
                    image_view
                        .centerYAnchor()
                        .constraintEqualToAnchor(&cell.centerYAnchor()),
                    image_view
                        .leadingAnchor()
                        .constraintEqualToAnchor_constant(&cell.leadingAnchor(), 2.0),
                    image_view.widthAnchor().constraintEqualToConstant(20.0),
                    labels
                        .centerYAnchor()
                        .constraintEqualToAnchor(&cell.centerYAnchor()),
                    labels
                        .leadingAnchor()
                        .constraintEqualToAnchor_constant(&image_view.trailingAnchor(), 8.0),
                    labels
                        .trailingAnchor()
                        .constraintEqualToAnchor_constant(&cell.trailingAnchor(), -2.0),
                ] {
                    constraint.setActive(true);
                }
                Some(Retained::into_super(cell))
            } else {
                None
            }
        }
    }

    impl KeyringViewController {
        #[unsafe(method(addOrRemoveCredential:))]
        fn add_or_remove_credential(&self, sender: &NSSegmentedControl) {
            if sender.selectedSegment() == 1
                && self
                    .ivars()
                    .credential_view_controller
                    .get()
                    .is_some_and(|controller| controller.is_draft())
            {
                self.confirm_credential_removal();
                return;
            }
            if let Some(window) = self.view().window() {
                window.makeFirstResponder(None);
            }
            if self
                .ivars()
                .credential_view_controller
                .get()
                .is_some_and(|controller| controller.is_saving())
            {
                return;
            }
            if sender.selectedSegment() == 0 {
                self.add_credential();
            } else {
                self.confirm_credential_removal();
            }
        }

        #[unsafe(method(done:))]
        fn done(&self, _sender: &NSButton) {
            if let Some(sheet) = self.view().window()
                && let Some(parent) = sheet.sheetParent()
            {
                sheet.makeFirstResponder(None);
                if let Some(credential_view_controller) =
                    self.ivars().credential_view_controller.get()
                    && credential_view_controller.is_saving()
                {
                    credential_view_controller.close_after_save();
                } else if sheet.attachedSheet().is_none() {
                    parent.endSheet(&sheet);
                }
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            let heading = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g("Keyring")),
                self.mtm(),
            );
            heading.setFont(Some(
                &NSFont::boldSystemFontOfSize(NSFont::systemFontSize()),
            ));
            let description = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g(
                    "Saved credentials can be chosen when adding a download.",
                )),
                self.mtm(),
            );
            let search_field = NSSearchField::new(self.mtm());
            search_field.setPlaceholderString(Some(&NSString::from_str(&translation::_g(
                "Search credentials…",
            ))));
            search_field.setSendsSearchStringImmediately(true);
            search_field.set_target_action(target, sel!(searchChanged:));
            let table_view = NSTableView::new(self.mtm());
            let column = NSTableColumn::initWithIdentifier(
                NSTableColumn::alloc(self.mtm()),
                ns_string!("name"),
            );
            column.setWidth(170.0);
            table_view.addTableColumn(&column);
            table_view.setHeaderView(None);
            table_view.setRowHeight(36.0);
            unsafe { table_view.setDataSource(Some(ProtocolObject::from_ref(self))) };
            unsafe { table_view.setDelegate(Some(ProtocolObject::from_ref(self))) };
            let scroll_view = NSScrollView::new(self.mtm());
            scroll_view.setBorderType(NSBorderType::BezelBorder);
            scroll_view.setHasVerticalScroller(true);
            scroll_view.setDocumentView(Some(&table_view));
            let no_results_label = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g("No Results Found")),
                self.mtm(),
            );
            no_results_label.setTextColor(Some(&NSColor::secondaryLabelColor()));
            let list_control = unsafe {
                NSSegmentedControl::segmentedControlWithImages_trackingMode_target_action(
                    &NSArray::from_retained_slice(&[
                        NSImage::symbol_or("plus", "key", &translation::_g("Add")),
                        NSImage::symbol_or("minus", "key", &translation::_g("Remove")),
                    ]),
                    NSSegmentSwitchTracking::Momentary,
                    Some(target),
                    Some(sel!(addOrRemoveCredential:)),
                    self.mtm(),
                )
            };
            let credential_view_controller = CredentialViewController::new(self.mtm());
            self.addChildViewController(&credential_view_controller);
            let detail_view = credential_view_controller.view();
            let done_button = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(&translation::_g("Done")),
                    Some(target),
                    Some(sel!(done:)),
                    self.mtm(),
                )
            };
            done_button.setKeyEquivalent(ns_string!("\r"));
            let form_box = NSBox::new(self.mtm());
            form_box.setTitlePosition(NSTitlePosition::NoTitle);
            let view = NSView::new(self.mtm());
            for subview in [
                &*heading as &NSView,
                &description,
                &search_field,
                &scroll_view,
                &no_results_label,
                &form_box,
                &detail_view,
                &list_control,
                &done_button,
            ] {
                subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(subview);
            }
            for constraint in [
                heading
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&view.topAnchor(), 20.0),
                heading
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 20.0),
                description
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&heading.bottomAnchor(), 4.0),
                description
                    .leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
                search_field
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&description.bottomAnchor(), 16.0),
                search_field
                    .leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
                search_field.widthAnchor().constraintEqualToConstant(180.0),
                scroll_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&search_field.bottomAnchor(), 8.0),
                scroll_view
                    .leadingAnchor()
                    .constraintEqualToAnchor(&search_field.leadingAnchor()),
                scroll_view
                    .trailingAnchor()
                    .constraintEqualToAnchor(&search_field.trailingAnchor()),
                scroll_view.heightAnchor().constraintEqualToConstant(340.0),
                no_results_label
                    .centerXAnchor()
                    .constraintEqualToAnchor(&scroll_view.centerXAnchor()),
                no_results_label
                    .centerYAnchor()
                    .constraintEqualToAnchor(&scroll_view.centerYAnchor()),
                form_box
                    .topAnchor()
                    .constraintEqualToAnchor(&search_field.topAnchor()),
                form_box
                    .bottomAnchor()
                    .constraintEqualToAnchor(&scroll_view.bottomAnchor()),
                form_box
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&search_field.trailingAnchor(), 12.0),
                form_box
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                detail_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&form_box.topAnchor(), 20.0),
                detail_view
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&form_box.leadingAnchor(), 20.0),
                detail_view
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&form_box.trailingAnchor(), -20.0),
                list_control
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&scroll_view.bottomAnchor(), 10.0),
                list_control
                    .leadingAnchor()
                    .constraintEqualToAnchor(&search_field.leadingAnchor()),
                list_control
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
                done_button
                    .centerYAnchor()
                    .constraintEqualToAnchor(&list_control.centerYAnchor()),
                done_button
                    .trailingAnchor()
                    .constraintEqualToAnchor(&form_box.trailingAnchor()),
            ] {
                constraint.setActive(true);
            }
            self.ivars()
                .credential_view_controller
                .get_or_init(|| credential_view_controller);
            self.ivars().done_button.get_or_init(|| done_button);
            self.ivars().list_control.get_or_init(|| list_control);
            self.ivars()
                .no_results_label
                .get_or_init(|| no_results_label);
            self.ivars().search_field.get_or_init(|| search_field);
            self.ivars().table_view.get_or_init(|| table_view);
            self.setView(&view);
            self.reload_table();
        }

        #[unsafe(method(searchChanged:))]
        fn on_search_changed(&self, _sender: &NSSearchField) {
            self.reload_table();
        }

        #[unsafe(method(viewDidAppear))]
        fn on_view_did_appear(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidAppear] };
            self.show_details();
        }
    }
);

impl CredentialViewController {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(CredentialViewControllerIvars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn close_after_save(&self) {
        self.ivars().closing.set(true);
    }

    fn discard_draft(&self) {
        self.ivars().draft.set(false);
    }

    fn draft_name(&self) -> Option<String> {
        self.ivars()
            .name_field
            .get()
            .map(|field| field.stringValue().to_string().trim().to_owned())
            .filter(|name| !name.is_empty() && self.is_draft())
    }

    fn icon_name(&self) -> Option<String> {
        self.ivars()
            .icon_picker
            .get()
            .map(|icon_picker| icon_picker.icon_name())
    }

    fn is_draft(&self) -> bool {
        self.ivars().draft.get()
    }

    fn is_saving(&self) -> bool {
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

    fn set_enabled(&self, enabled: bool) {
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

    fn show_credential(&self, credential: Option<&Credential>, taken_names: Vec<String>) {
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

    fn show_draft(&self, taken_names: Vec<String>) {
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

impl KeyringViewController {
    pub fn new(credentials: Vec<Credential>, mtm: MainThreadMarker) -> Retained<Self> {
        let selected = credentials
            .first()
            .map(|credential| credential.name().to_owned());
        let this = Self::alloc(mtm).set_ivars(Ivars {
            credentials: RefCell::new(credentials),
            selected: RefCell::new(selected),
            ..Ivars::default()
        });
        unsafe { msg_send![super(this), init] }
    }

    fn add_credential(&self) {
        if let Some(credential_view_controller) = self.ivars().credential_view_controller.get() {
            *self.ivars().selected.borrow_mut() = None;
            if let Some(search_field) = self.ivars().search_field.get() {
                search_field.setStringValue(ns_string!(""));
            }
            let taken_names = self
                .ivars()
                .credentials
                .borrow()
                .iter()
                .map(|credential| credential.name().to_lowercase())
                .collect();
            credential_view_controller.show_draft(taken_names);
            self.reload_table();
        }
    }

    fn confirm_credential_removal(&self) {
        if let Some(credential_view_controller) = self.ivars().credential_view_controller.get()
            && credential_view_controller.is_draft()
        {
            credential_view_controller.discard_draft();
            if let Some(window) = self.view().window() {
                window.makeFirstResponder(None);
            }
            *self.ivars().selected.borrow_mut() = self
                .ivars()
                .credentials
                .borrow()
                .first()
                .map(|credential| credential.name().to_owned());
            self.reload_table();
            return;
        }
        let selected = self.ivars().selected.borrow().clone();
        let credential = self
            .ivars()
            .credentials
            .borrow()
            .iter()
            .find(|credential| Some(credential.name()) == selected.as_deref())
            .cloned();
        if let Some(credential) = credential
            && let Some(window) = self.view().window()
        {
            let alert = NSAlert::new(self.mtm());
            alert.setMessageText(&NSString::from_str(&translation::_g("Remove Credential?")));
            alert.setInformativeText(&NSString::from_str(&translation::_f(
                "“{0}” will be removed.",
                &[&credential.name()],
            )));
            let remove_button =
                alert.addButtonWithTitle(&NSString::from_str(&translation::_g("Remove")));
            remove_button.setHasDestructiveAction(true);
            remove_button.setKeyEquivalent(ns_string!(""));
            alert
                .addButtonWithTitle(&NSString::from_str(&translation::_g("Cancel")))
                .setKeyEquivalent(ns_string!("\u{1b}"));
            let this = self.retain();
            alert.beginSheetModalForWindow_completionHandler(
                &window,
                Some(&RcBlock::new(move |response| {
                    if response == NSAlertFirstButtonReturn {
                        let id = credential.id().to_owned();
                        this.set_busy(true);
                        if let Some(controller) = this.ivars().credential_view_controller.get() {
                            controller.set_enabled(false);
                        }
                        DispatchQueue::run_blocking(
                            move || keyring::remove(&id),
                            {
                                let this = this.clone();
                                move |result, mtm| {
                                    this.set_busy(false);
                                    if let Some(controller) =
                                        this.ivars().credential_view_controller.get()
                                    {
                                        controller.set_enabled(true);
                                    }
                                    if let Err(error) = result {
                                        ErrorAlert::new(&error, mtm)
                                            .run(this.view().window().as_deref());
                                    }
                                    *this.ivars().selected.borrow_mut() = None;
                                    this.reload();
                                }
                            },
                            this.mtm(),
                        );
                    }
                })),
            );
        }
    }

    fn reload(&self) {
        match keyring::all() {
            Ok(credentials) => *self.ivars().credentials.borrow_mut() = credentials,
            Err(error) => ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref()),
        }
        self.reload_table();
    }

    fn reload_table(&self) {
        if let Some(credential_view_controller) = self.ivars().credential_view_controller.get()
            && let Some(list_control) = self.ivars().list_control.get()
            && let Some(no_results_label) = self.ivars().no_results_label.get()
            && let Some(search_field) = self.ivars().search_field.get()
            && let Some(table_view) = self.ivars().table_view.get()
        {
            let search = search_field.stringValue().to_string();
            *self.ivars().visible.borrow_mut() = self
                .ivars()
                .credentials
                .borrow()
                .iter()
                .enumerate()
                .filter(|(_, credential)| credential.contains(&search))
                .map(|(index, _)| index)
                .collect();
            let is_empty = self.ivars().credentials.borrow().is_empty();
            list_control.setEnabled_forSegment(!credential_view_controller.is_draft(), 0);
            search_field.setEnabled(!is_empty);
            no_results_label.setHidden(is_empty || !self.ivars().visible.borrow().is_empty());
            self.ivars().reloading.set(true);
            unsafe { table_view.deselectAll(None) };
            table_view.reloadData();
            let selected = self.ivars().selected.borrow().clone();
            let row = if credential_view_controller.is_draft() {
                Some(self.ivars().visible.borrow().len())
            } else {
                self.ivars().visible.borrow().iter().position(|index| {
                    self.ivars()
                        .credentials
                        .borrow()
                        .get(*index)
                        .map(Credential::name)
                        == selected.as_deref()
                })
            };
            if let Some(row) = row {
                table_view.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(row),
                    false,
                );
                table_view.scrollRowToVisible(row as isize);
            }
            self.ivars().reloading.set(false);
            self.show_details();
        }
    }

    fn set_busy(&self, busy: bool) {
        if let Some(done_button) = self.ivars().done_button.get()
            && let Some(list_control) = self.ivars().list_control.get()
            && let Some(search_field) = self.ivars().search_field.get()
            && let Some(table_view) = self.ivars().table_view.get()
        {
            done_button.setEnabled(!busy);
            list_control.setEnabled(!busy);
            search_field.setEnabled(!busy);
            table_view.setEnabled(!busy);
        }
    }

    fn set_done_enabled(&self, enabled: bool) {
        if let Some(done_button) = self.ivars().done_button.get() {
            done_button.setEnabled(enabled);
        }
    }

    fn show_details(&self) {
        if let Some(credential_view_controller) = self.ivars().credential_view_controller.get()
            && let Some(list_control) = self.ivars().list_control.get()
        {
            let selected = self.ivars().selected.borrow().clone();
            let credential = self
                .ivars()
                .credentials
                .borrow()
                .iter()
                .find(|credential| Some(credential.name()) == selected.as_deref())
                .cloned();
            let is_draft = credential_view_controller.is_draft();
            list_control.setEnabled_forSegment(credential.is_some() || is_draft, 1);
            if credential.is_some() || !is_draft {
                let taken_names = self
                    .ivars()
                    .credentials
                    .borrow()
                    .iter()
                    .filter(|other| Some(other.name()) != selected.as_deref())
                    .map(|other| other.name().to_lowercase())
                    .collect();
                credential_view_controller.show_credential(credential.as_ref(), taken_names);
            }
        }
    }

    fn show_saved(&self, name: String, added: bool) {
        if added && let Some(search_field) = self.ivars().search_field.get() {
            search_field.setStringValue(ns_string!(""));
        }
        *self.ivars().selected.borrow_mut() = Some(name);
        self.reload();
    }
}

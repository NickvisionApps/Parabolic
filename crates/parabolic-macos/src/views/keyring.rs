use crate::{
    controls::error::ErrorAlert,
    helpers::traits::{DispatchQueueExt, NSControlExt, NSImageExt},
    views::keyring::credential::CredentialViewController,
};
use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSBorderType, NSBox, NSButton, NSColor,
    NSControlTextEditingDelegate, NSFont, NSImage, NSImageView, NSLayoutAttribute,
    NSLayoutConstraintOrientation, NSLayoutPriorityDefaultLow, NSLineBreakMode, NSScrollView,
    NSSearchField, NSSegmentSwitchTracking, NSSegmentedControl, NSStackView, NSTableCellView,
    NSTableColumn, NSTableView, NSTableViewDataSource, NSTableViewDelegate, NSTextField,
    NSTitlePosition, NSUserInterfaceLayoutOrientation, NSView, NSViewController,
};
use objc2_foundation::{
    NSArray, NSIndexSet, NSNotification, NSObjectProtocol, NSString, ns_string,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::cell::{Cell, OnceCell, RefCell};

pub mod credential;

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

    pub fn reload(&self) {
        match keyring::all() {
            Ok(credentials) => *self.ivars().credentials.borrow_mut() = credentials,
            Err(error) => ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref()),
        }
        self.reload_table();
    }

    pub fn reload_table(&self) {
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

    pub fn set_busy(&self, busy: bool) {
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

    pub fn set_done_enabled(&self, enabled: bool) {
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

    pub fn show_saved(&self, name: String, added: bool) {
        if added && let Some(search_field) = self.ivars().search_field.get() {
            search_field.setStringValue(ns_string!(""));
        }
        *self.ivars().selected.borrow_mut() = Some(name);
        self.reload();
    }
}

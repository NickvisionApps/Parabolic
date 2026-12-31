use crate::{
    controls::{error::PrbErrorDialog, icon::PrbIconRow},
    helpers::traits::{PrbButtonExt, PrbDateTimeExt, PrbEntryRowExt, PrbImageExt},
};
use adw::{
    glib::{self, Object, clone, subclass::Signal},
    gtk::gio,
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::{
    cell::{Cell, RefCell},
    sync::OnceLock,
};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbCredentialPage {
        add_button: gtk::Button,
        cancel_button: gtk::Button,
        created_row: adw::ActionRow,
        credential: RefCell<Option<Credential>>,
        date_group: adw::PreferencesGroup,
        draft: Cell<bool>,
        form: gtk::Box,
        header_bar: adw::HeaderBar,
        icon_row: PrbIconRow,
        modified_row: adw::ActionRow,
        name_row: adw::EntryRow,
        note_button: gtk::Button,
        note_view: gtk::TextView,
        password_row: adw::PasswordEntryRow,
        remove_button: gtk::Button,
        stack: gtk::Stack,
        taken_names: RefCell<Vec<String>>,
        url_row: adw::EntryRow,
        username_row: adw::EntryRow,
    }

    impl PrbCredentialPage {
        pub fn add_button(&self) -> &gtk::Button {
            &self.add_button
        }

        pub fn cancel_button(&self) -> &gtk::Button {
            &self.cancel_button
        }

        pub fn created_row(&self) -> &adw::ActionRow {
            &self.created_row
        }

        pub fn credential(&self) -> &RefCell<Option<Credential>> {
            &self.credential
        }

        pub fn date_group(&self) -> &adw::PreferencesGroup {
            &self.date_group
        }

        pub fn is_draft(&self) -> bool {
            self.draft.get()
        }

        pub fn set_draft(&self, value: bool) {
            self.draft.set(value);
        }

        pub fn form(&self) -> &gtk::Box {
            &self.form
        }

        pub fn header_bar(&self) -> &adw::HeaderBar {
            &self.header_bar
        }

        pub fn icon_row(&self) -> &PrbIconRow {
            &self.icon_row
        }

        pub fn modified_row(&self) -> &adw::ActionRow {
            &self.modified_row
        }

        pub fn name_row(&self) -> &adw::EntryRow {
            &self.name_row
        }

        pub fn note_button(&self) -> &gtk::Button {
            &self.note_button
        }

        pub fn note_view(&self) -> &gtk::TextView {
            &self.note_view
        }

        pub fn password_row(&self) -> &adw::PasswordEntryRow {
            &self.password_row
        }

        pub fn remove_button(&self) -> &gtk::Button {
            &self.remove_button
        }

        pub fn stack(&self) -> &gtk::Stack {
            &self.stack
        }

        pub fn taken_names(&self) -> &RefCell<Vec<String>> {
            &self.taken_names
        }

        pub fn url_row(&self) -> &adw::EntryRow {
            &self.url_row
        }

        pub fn username_row(&self) -> &adw::EntryRow {
            &self.username_row
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbCredentialPage {
        type ParentType = adw::NavigationPage;
        type Type = super::PrbCredentialPage;

        const NAME: &'static str = "PrbCredentialPage";
    }

    impl NavigationPageImpl for PrbCredentialPage {}

    impl ObjectImpl for PrbCredentialPage {
        fn constructed(&self) {
            self.parent_constructed();
            let this = self.obj().clone();
            self.cancel_button.set_label(&translation::_g("Cancel"));
            self.cancel_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.cancel_draft()
            ));
            self.add_button.set_label(&translation::_g("Add"));
            self.add_button.add_css_class("suggested-action");
            self.add_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.add()
            ));
            self.header_bar.pack_start(&self.cancel_button);
            self.header_bar.pack_end(&self.add_button);
            self.header_bar.pack_end(&self.remove_button);
            let name_group = adw::PreferencesGroup::new();
            self.icon_row.set_default_icon("dialog-password-symbolic");
            self.icon_row.connect_icon_selected(clone!(
                #[weak]
                this,
                move || this.on_icon_selected()
            ));
            self.name_row.connect_changed(clone!(
                #[weak]
                this,
                move |_| this.on_fields_changed()
            ));
            self.name_row.connect_apply(clone!(
                #[weak]
                this,
                move |_| this.on_name_applied()
            ));
            self.name_row.connect_entry_activated(clone!(
                #[weak]
                this,
                move |_| this.on_entry_activated()
            ));
            self.name_row.mark_required();
            name_group.add(&self.name_row);
            name_group.add(&self.icon_row);
            let account_group = adw::PreferencesGroup::new();
            self.username_row.set_title(&translation::_g("Username"));
            self.username_row.connect_apply(clone!(
                #[weak]
                this,
                move |_| this.on_username_applied()
            ));
            self.username_row.connect_entry_activated(clone!(
                #[weak]
                this,
                move |_| this.on_entry_activated()
            ));
            account_group.add(&self.username_row);
            self.password_row.set_title(&translation::_f(
                "{0} (Required)",
                &[&translation::_g("Password")],
            ));
            self.password_row
                .upcast_ref::<adw::EntryRow>()
                .mark_required();
            self.password_row.connect_changed(clone!(
                #[weak]
                this,
                move |_| this.on_fields_changed()
            ));
            self.password_row.connect_apply(clone!(
                #[weak]
                this,
                move |_| this.on_password_applied()
            ));
            self.password_row.connect_entry_activated(clone!(
                #[weak]
                this,
                move |_| this.on_entry_activated()
            ));
            account_group.add(&self.password_row);
            self.url_row.set_title(&translation::_g("URL"));
            self.url_row.set_input_purpose(gtk::InputPurpose::Url);
            self.url_row.connect_apply(clone!(
                #[weak]
                this,
                move |_| this.on_url_applied()
            ));
            self.url_row.connect_entry_activated(clone!(
                #[weak]
                this,
                move |_| this.on_entry_activated()
            ));
            account_group.add(&self.url_row);
            self.note_button.set_label(&translation::_g("Apply"));
            self.note_button.set_valign(gtk::Align::Center);
            self.note_button.add_css_class("flat");
            self.note_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.on_note_applied()
            ));
            let note_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Note"))
                .header_suffix(&self.note_button)
                .build();
            self.note_view.set_accepts_tab(false);
            self.note_view.set_bottom_margin(12);
            self.note_view.set_left_margin(12);
            self.note_view.set_right_margin(12);
            self.note_view.set_top_margin(12);
            self.note_view.set_wrap_mode(gtk::WrapMode::WordChar);
            self.note_view
                .update_property(&[gtk::accessible::Property::Label(&translation::_g("Note"))]);
            self.note_view.add_css_class("inline");
            self.note_view.buffer().connect_changed(clone!(
                #[weak]
                this,
                move |_| this.on_note_changed()
            ));
            let note_window = gtk::ScrolledWindow::builder()
                .child(&self.note_view)
                .hscrollbar_policy(gtk::PolicyType::Never)
                .height_request(96)
                .overflow(gtk::Overflow::Hidden)
                .build();
            note_window.add_css_class("card");
            note_group.add(&note_window);
            self.created_row.set_title(&translation::_g("Created"));
            self.created_row.add_css_class("property");
            self.date_group.add(&self.created_row);
            self.modified_row.set_title(&translation::_g("Modified"));
            self.modified_row.add_css_class("property");
            self.date_group.add(&self.modified_row);
            self.remove_button.set_icon_name("user-trash-symbolic");
            self.remove_button
                .set_tooltip_text(Some(&translation::_g("Remove")));
            self.remove_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.remove()
            ));
            self.form.set_orientation(gtk::Orientation::Vertical);
            self.form.set_spacing(18);
            self.form.set_margin_bottom(24);
            self.form.set_margin_end(12);
            self.form.set_margin_start(12);
            self.form.set_margin_top(12);
            self.form.append(&name_group);
            self.form.append(&account_group);
            self.form.append(&note_group);
            self.form.append(&self.date_group);
            self.stack.add_named(
                &adw::StatusPage::builder()
                    .icon_name("dialog-password-symbolic")
                    .title(translation::_g("No Credential Selected"))
                    .build(),
                Some("none"),
            );
            self.stack.add_named(
                &gtk::ScrolledWindow::builder()
                    .child(&adw::Clamp::builder().child(&self.form).build())
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .build(),
                Some("form"),
            );
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&self.header_bar);
            toolbar_view.set_content(Some(&self.stack));
            this.set_child(Some(&toolbar_view));
            let escape_controller = gtk::ShortcutController::new();
            escape_controller.add_shortcut(gtk::Shortcut::new(
                gtk::ShortcutTrigger::parse_string("Escape"),
                Some(gtk::CallbackAction::new(clone!(
                    #[weak]
                    this,
                    #[upgrade_or]
                    glib::Propagation::Proceed,
                    move |_, _| this.on_escape_pressed()
                ))),
            ));
            this.add_controller(escape_controller);
            this.show_credential(None, Vec::new());
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("added").build(),
                    Signal::builder("changed").build(),
                    Signal::builder("closed").build(),
                ]
            })
        }
    }

    impl WidgetImpl for PrbCredentialPage {}

    #[derive(Debug, Default)]
    pub struct PrbKeyringDialog {
        credential_page: PrbCredentialPage,
        credentials: RefCell<Vec<Credential>>,
        list_stack: gtk::Stack,
        names: gtk::StringList,
        reloading: Cell<bool>,
        search_entry: gtk::SearchEntry,
        selection: gtk::SingleSelection,
        sidebar_view: adw::ToolbarView,
        split_view: adw::NavigationSplitView,
        stack: gtk::Stack,
    }

    impl PrbKeyringDialog {
        pub fn credential_page(&self) -> &PrbCredentialPage {
            &self.credential_page
        }

        pub fn credentials(&self) -> &RefCell<Vec<Credential>> {
            &self.credentials
        }

        pub fn list_stack(&self) -> &gtk::Stack {
            &self.list_stack
        }

        pub fn names(&self) -> &gtk::StringList {
            &self.names
        }

        pub fn is_reloading(&self) -> bool {
            self.reloading.get()
        }

        pub fn set_reloading(&self, value: bool) {
            self.reloading.set(value);
        }

        pub fn search_entry(&self) -> &gtk::SearchEntry {
            &self.search_entry
        }

        pub fn selection(&self) -> &gtk::SingleSelection {
            &self.selection
        }

        pub fn sidebar_view(&self) -> &adw::ToolbarView {
            &self.sidebar_view
        }

        pub fn split_view(&self) -> &adw::NavigationSplitView {
            &self.split_view
        }

        pub fn stack(&self) -> &gtk::Stack {
            &self.stack
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbKeyringDialog {
        type ParentType = adw::Dialog;
        type Type = super::PrbKeyringDialog;

        const NAME: &'static str = "PrbKeyringDialog";
    }

    impl AdwDialogImpl for PrbKeyringDialog {}

    impl ObjectImpl for PrbKeyringDialog {
        fn constructed(&self) {
            self.parent_constructed();
            let this = self.obj().clone();
            let add_button = gtk::Button::with_flat_icon(
                "list-add-symbolic",
                &translation::_g("Add Credential"),
            );
            add_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.add_credential()
            ));
            let search_button = gtk::ToggleButton::builder()
                .icon_name("system-search-symbolic")
                .tooltip_text(translation::_g("Search"))
                .build();
            let search_bar = gtk::SearchBar::new();
            self.search_entry
                .set_placeholder_text(Some(&translation::_g("Search credentials…")));
            self.search_entry.set_hexpand(true);
            self.search_entry.connect_search_changed(clone!(
                #[weak]
                this,
                move |_| this.on_search_changed()
            ));
            search_bar.set_child(Some(&self.search_entry));
            search_bar.connect_entry(&self.search_entry);
            search_button
                .bind_property("active", &search_bar, "search-mode-enabled")
                .bidirectional()
                .build();
            let sidebar_header_bar = adw::HeaderBar::new();
            sidebar_header_bar.pack_start(&add_button);
            sidebar_header_bar.pack_end(&search_button);
            let factory = gtk::SignalListItemFactory::new();
            factory.connect_setup(clone!(
                #[weak]
                this,
                move |_, item| this.on_row_setup(item)
            ));
            factory.connect_bind(clone!(
                #[weak]
                this,
                move |_, item| this.on_row_bound(item)
            ));
            self.selection.set_autoselect(false);
            self.selection.set_can_unselect(true);
            self.selection.set_model(Some(&self.names));
            self.selection.connect_selected_item_notify(clone!(
                #[weak]
                this,
                move |_| this.on_credential_selected()
            ));
            let list_view = gtk::ListView::new(Some(self.selection.clone()), Some(factory));
            list_view.add_css_class("navigation-sidebar");
            list_view.connect_activate(clone!(
                #[weak]
                this,
                move |_, _| this.show_details()
            ));
            self.split_view
                .bind_property("collapsed", &list_view, "single-click-activate")
                .sync_create()
                .build();
            self.list_stack.add_named(
                &gtk::ScrolledWindow::builder()
                    .child(&list_view)
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .build(),
                Some("list"),
            );
            let no_results_page = adw::StatusPage::builder()
                .icon_name("edit-find-symbolic")
                .title(translation::_g("No Results Found"))
                .build();
            no_results_page.add_css_class("compact");
            self.list_stack
                .add_named(&no_results_page, Some("no-results"));
            self.sidebar_view.add_top_bar(&sidebar_header_bar);
            self.sidebar_view.add_top_bar(&search_bar);
            self.sidebar_view.set_content(Some(&self.list_stack));
            search_bar.set_key_capture_widget(Some(&self.sidebar_view));
            self.split_view.set_sidebar(Some(&adw::NavigationPage::new(
                &self.sidebar_view,
                &translation::_g("Keyring"),
            )));
            self.credential_page.connect_added(clone!(
                #[weak]
                this,
                move || this.on_credential_added()
            ));
            self.credential_page.connect_changed(clone!(
                #[weak]
                this,
                move || this.on_credential_changed()
            ));
            self.credential_page.connect_closed(clone!(
                #[weak]
                this,
                move || this.on_credential_closed()
            ));
            self.split_view.set_content(Some(&self.credential_page));
            self.split_view.set_max_sidebar_width(280.0);
            let empty_button = gtk::Button::with_label(&translation::_g("Add Credential"));
            empty_button.set_halign(gtk::Align::Center);
            empty_button.add_css_class("pill");
            empty_button.add_css_class("suggested-action");
            empty_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.add_credential()
            ));
            let empty_view = adw::ToolbarView::new();
            empty_view.add_top_bar(&adw::HeaderBar::new());
            empty_view.set_content(Some(
                &adw::StatusPage::builder()
                    .icon_name("dialog-password-symbolic")
                    .title(translation::_g("No Credentials"))
                    .child(&empty_button)
                    .build(),
            ));
            self.stack.add_named(&empty_view, Some("empty"));
            self.stack.add_named(&self.split_view, Some("credentials"));
            this.set_child(Some(&self.stack));
            this.set_title(&translation::_g("Keyring"));
            this.set_content_width(760);
            this.set_content_height(640);
            this.set_size_request(360, 200);
            let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MaxWidth,
                560.0,
                adw::LengthUnit::Sp,
            ));
            breakpoint.add_setter(&self.split_view, "collapsed", Some(&true.to_value()));
            this.add_breakpoint(breakpoint);
        }
    }

    impl WidgetImpl for PrbKeyringDialog {}
}

glib::wrapper! {
    pub struct PrbCredentialPage(ObjectSubclass<imp::PrbCredentialPage>)
        @extends adw::NavigationPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

glib::wrapper! {
    pub struct PrbKeyringDialog(ObjectSubclass<imp::PrbKeyringDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbCredentialPage {
    fn add(&self) {
        let mut credential = Credential::new(
            self.imp().name_row().text().trim(),
            self.imp().url_row().text().trim(),
            self.imp().username_row().text(),
            self.imp().password_row().text(),
        );
        credential.set_icon(self.imp().icon_row().icon());
        credential.set_note(self.note());
        self.save_password(credential);
    }

    fn cancel_draft(&self) {
        self.show_credential(None, Vec::new());
        self.emit_by_name::<()>("closed", &[]);
    }

    fn connect_added(&self, callback: impl Fn() + 'static) {
        self.connect_local("added", false, move |_| {
            callback();
            None
        });
    }

    fn connect_changed(&self, callback: impl Fn() + 'static) {
        self.connect_local("changed", false, move |_| {
            callback();
            None
        });
    }

    fn connect_closed(&self, callback: impl Fn() + 'static) {
        self.connect_local("closed", false, move |_| {
            callback();
            None
        });
    }

    fn name(&self) -> Option<String> {
        self.imp()
            .credential()
            .borrow()
            .as_ref()
            .map(|credential| credential.name().to_owned())
    }

    fn note(&self) -> String {
        let buffer = self.imp().note_view().buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .to_string()
    }

    fn on_entry_activated(&self) {
        if self.imp().is_draft() && self.imp().add_button().is_sensitive() {
            self.add();
        }
    }

    fn on_escape_pressed(&self) -> glib::Propagation {
        if !self.imp().is_draft() {
            return glib::Propagation::Proceed;
        }
        self.cancel_draft();
        glib::Propagation::Stop
    }

    fn on_fields_changed(&self) {
        let name = self.imp().name_row().text().trim().to_lowercase();
        let taken = self
            .imp()
            .taken_names()
            .borrow()
            .iter()
            .any(|taken| taken.to_lowercase() == name);
        if taken {
            self.imp()
                .name_row()
                .set_title(&translation::_g("Name (Already Exists)"));
            self.imp().name_row().add_css_class("error");
        } else {
            self.imp().name_row().set_title(&translation::_f(
                "{0} (Required)",
                &[&translation::_g("Name")],
            ));
            self.imp().name_row().remove_css_class("error");
        }
        self.imp().add_button().set_sensitive(
            !taken && !name.is_empty() && !self.imp().password_row().text().trim().is_empty(),
        );
    }

    fn on_icon_selected(&self) {
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_icon(self.imp().icon_row().icon());
        self.save(credential);
    }

    fn on_name_applied(&self) {
        let name = self.imp().name_row().text().trim().to_owned();
        if name.is_empty() {
            let stored = self.name().unwrap_or_default();
            self.show_apply_buttons(false);
            self.imp().name_row().set_text(&stored);
            self.show_apply_buttons(true);
            return;
        }
        if self
            .imp()
            .taken_names()
            .borrow()
            .iter()
            .any(|taken| taken.to_lowercase() == name.to_lowercase())
        {
            return;
        }
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_name(name);
        self.save(credential);
    }

    fn on_note_applied(&self) {
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_note(self.note());
        self.save(credential);
    }

    fn on_note_changed(&self) {
        let changed = self
            .imp()
            .credential()
            .borrow()
            .as_ref()
            .is_some_and(|credential| credential.note() != self.note());
        self.imp().note_button().set_visible(changed);
    }

    fn on_password_applied(&self) {
        if self.imp().password_row().text().trim().is_empty() {
            let stored = self
                .imp()
                .credential()
                .borrow()
                .as_ref()
                .map(|credential| credential.password().to_owned())
                .unwrap_or_default();
            self.show_apply_buttons(false);
            self.imp().password_row().set_text(&stored);
            self.show_apply_buttons(true);
            return;
        }
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_password(self.imp().password_row().text());
        self.save_password(credential);
    }

    fn on_url_applied(&self) {
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_url(self.imp().url_row().text().trim());
        self.save(credential);
    }

    fn on_username_applied(&self) {
        let Some(mut credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        credential.set_username(self.imp().username_row().text());
        self.save(credential);
    }

    fn remove(&self) {
        let Some(credential) = self.imp().credential().borrow().clone() else {
            return;
        };
        let dialog = adw::AlertDialog::new(
            Some(&translation::_g("Remove Credential?")),
            Some(&translation::_f(
                "“{0}” will be removed.",
                &[&credential.name()],
            )),
        );
        dialog.add_response("cancel", &translation::_g("Cancel"));
        dialog.add_response("remove", &translation::_g("Remove"));
        dialog.set_close_response("cancel");
        dialog.set_default_response(Some("cancel"));
        dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                if dialog.choose_future(Some(&this)).await == "remove" {
                    this.set_busy(true);
                    let result = gio::spawn_blocking(move || keyring::remove(credential.id()))
                        .await
                        .expect("the credential removal panicked");
                    this.set_busy(false);
                    if let Err(error) = result {
                        PrbErrorDialog::new(&error).present(Some(&this));
                    }
                    this.show_credential(None, Vec::new());
                    this.emit_by_name::<()>("closed", &[]);
                }
            }
        ));
    }

    fn save(&self, credential: Credential) {
        let mut written = credential.clone();
        written.set_password("");
        match keyring::update(&written) {
            Ok(()) => {
                self.imp().credential().replace(Some(credential));
                self.on_note_changed();
                self.emit_by_name::<()>("changed", &[]);
            }
            Err(error) => PrbErrorDialog::new(&error).present(Some(self)),
        }
    }

    fn save_password(&self, credential: Credential) {
        let added = self.imp().is_draft();
        self.set_busy(true);
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                let (result, credential) = gio::spawn_blocking(move || {
                    if added {
                        (keyring::add(&credential), credential)
                    } else {
                        (keyring::update(&credential), credential)
                    }
                })
                .await
                .expect("the credential save panicked");
                this.set_busy(false);
                match result {
                    Ok(()) => {
                        if added {
                            this.imp().set_draft(false);
                            this.set_can_pop(true);
                            this.imp().credential().replace(Some(credential));
                            this.show_apply_buttons(true);
                            this.emit_by_name::<()>("added", &[]);
                        } else {
                            this.imp().credential().replace(Some(credential));
                            this.on_note_changed();
                            this.emit_by_name::<()>("changed", &[]);
                        }
                    }
                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                }
            }
        ));
    }

    fn set_busy(&self, busy: bool) {
        if let Some(dialog) = self
            .ancestor(adw::Dialog::static_type())
            .and_downcast::<adw::Dialog>()
        {
            dialog.set_can_close(!busy);
            if let Some(child) = dialog.child() {
                child.set_sensitive(!busy);
            }
        }
    }

    fn show_apply_buttons(&self, show: bool) {
        for row in [
            self.imp().name_row(),
            self.imp().username_row(),
            self.imp().password_row().upcast_ref(),
            self.imp().url_row(),
        ] {
            row.set_show_apply_button(show);
        }
    }

    fn show_credential(&self, credential: Option<&Credential>, taken_names: Vec<String>) {
        let is_current =
            !self.imp().is_draft() && credential.map(|c| c.name().to_owned()) == self.name();
        self.imp().set_draft(false);
        self.set_can_pop(true);
        self.imp().taken_names().replace(taken_names);
        self.imp().cancel_button().set_visible(false);
        self.imp().add_button().set_visible(false);
        self.imp().header_bar().set_show_end_title_buttons(true);
        self.imp().remove_button().set_visible(credential.is_some());
        let Some(credential) = credential else {
            self.imp().credential().replace(None);
            self.imp().stack().set_visible_child_name("none");
            self.imp().header_bar().set_show_title(false);
            self.set_title(&translation::_g("Keyring"));
            return;
        };
        let password = self
            .imp()
            .credential()
            .borrow()
            .as_ref()
            .filter(|_| is_current)
            .map(|current| current.password().to_owned());
        let mut shown = credential.clone();
        shown.set_password(password.unwrap_or_default());
        self.imp().credential().replace(Some(shown));
        self.imp().header_bar().set_show_title(true);
        self.set_title(credential.name());
        self.imp().stack().set_visible_child_name("form");
        self.imp().date_group().set_visible(true);
        self.imp()
            .created_row()
            .set_subtitle(&glib::DateTime::date_text(credential.created_on()));
        self.imp()
            .modified_row()
            .set_subtitle(&glib::DateTime::date_text(credential.modified_on()));
        if is_current {
            self.on_fields_changed();
            return;
        }
        self.show_fields(credential);
        self.imp().form().set_sensitive(false);
        let id = credential.id().to_owned();
        let name = credential.name().to_owned();
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                let result = gio::spawn_blocking(move || keyring::get(&id))
                    .await
                    .expect("the credential load panicked");
                if this.name().as_deref() != Some(&name)
                    || !this.imp().password_row().text().is_empty()
                {
                    return;
                }
                match result {
                    Ok(credential) => {
                        if let Some(current) = this.imp().credential().borrow_mut().as_mut() {
                            current.set_password(credential.password());
                        }
                        this.imp().password_row().set_show_apply_button(false);
                        this.imp().password_row().set_text(credential.password());
                        this.imp().password_row().set_show_apply_button(true);
                    }
                    Err(keyring::Error::NotFound) => {}
                    Err(error) => {
                        PrbErrorDialog::new(&error).present(Some(&this));
                    }
                }
                this.imp().form().set_sensitive(true);
            }
        ));
    }

    fn show_draft(&self, taken_names: Vec<String>) {
        self.imp().set_draft(true);
        self.set_can_pop(false);
        self.imp().credential().replace(None);
        self.imp().taken_names().replace(taken_names);
        self.imp().cancel_button().set_visible(true);
        self.imp().add_button().set_visible(true);
        self.imp().header_bar().set_show_end_title_buttons(false);
        self.imp().header_bar().set_show_title(true);
        self.set_title(&translation::_g("New Credential"));
        self.imp().stack().set_visible_child_name("form");
        self.imp().date_group().set_visible(false);
        self.imp().remove_button().set_visible(false);
        self.imp().form().set_sensitive(true);
        self.show_fields(&Credential::default());
        self.imp().name_row().grab_focus();
    }

    fn show_fields(&self, credential: &Credential) {
        self.show_apply_buttons(false);
        self.imp().icon_row().set_icon(credential.icon());
        self.imp().name_row().set_text(credential.name());
        self.imp().username_row().set_text(credential.username());
        self.imp().password_row().set_text("");
        self.imp().url_row().set_text(credential.url());
        self.imp().note_view().buffer().set_text(credential.note());
        self.on_note_changed();
        self.on_fields_changed();
        if !self.imp().is_draft() {
            self.show_apply_buttons(true);
        }
    }
}

impl Default for PrbCredentialPage {
    fn default() -> Self {
        Object::new()
    }
}

impl PrbKeyringDialog {
    pub fn new(credentials: Vec<Credential>) -> Self {
        let this = Self::default();
        let first = credentials
            .first()
            .map(|credential| credential.name().to_owned());
        this.imp().credentials().replace(credentials);
        this.show_loaded(first.as_deref());
        this
    }

    fn add_credential(&self) {
        self.imp()
            .selection()
            .set_selected(gtk::INVALID_LIST_POSITION);
        self.imp().stack().set_visible_child_name("credentials");
        self.imp().split_view().set_show_content(true);
        self.imp().sidebar_view().set_sensitive(false);
        self.imp().credential_page().show_draft(
            self.imp()
                .credentials()
                .borrow()
                .iter()
                .map(|credential| credential.name().to_owned())
                .collect(),
        );
    }

    fn on_credential_added(&self) {
        self.imp().sidebar_view().set_sensitive(true);
        self.imp().search_entry().set_text("");
        self.reload(self.imp().credential_page().name().as_deref());
    }

    fn on_credential_changed(&self) {
        self.reload(self.imp().credential_page().name().as_deref());
    }

    fn on_credential_closed(&self) {
        self.imp().sidebar_view().set_sensitive(true);
        self.imp().split_view().set_show_content(false);
        self.reload(None);
    }

    fn on_credential_selected(&self) {
        if self.imp().is_reloading() {
            return;
        }
        if let Some(name) = self.selected_name() {
            self.show_credential(&name);
        }
    }

    fn on_row_bound(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>()
            && let Some(name) = item.item().and_downcast::<gtk::StringObject>()
            && let Some(row) = item.child()
            && let Some(image) = row.first_child().and_downcast::<gtk::Image>()
            && let Some(labels) = row.last_child()
            && let Some(name_label) = labels.first_child().and_downcast::<gtk::Label>()
            && let Some(username_label) = labels.last_child().and_downcast::<gtk::Label>()
            && let Some(credential) = self
                .imp()
                .credentials()
                .borrow()
                .iter()
                .find(|credential| credential.name() == name.string())
        {
            image.set_icon_name_or(credential.icon(), "dialog-password-symbolic");
            name_label.set_label(credential.name());
            username_label.set_label(credential.username());
            username_label.set_visible(!credential.username().is_empty());
        }
    }

    fn on_row_setup(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            let image = gtk::Image::new();
            let name_label = gtk::Label::builder()
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .xalign(0.0)
                .build();
            let username_label = gtk::Label::builder()
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .xalign(0.0)
                .build();
            username_label.add_css_class("caption");
            username_label.add_css_class("dimmed");
            let labels = gtk::Box::new(gtk::Orientation::Vertical, 2);
            labels.set_valign(gtk::Align::Center);
            labels.append(&name_label);
            labels.append(&username_label);
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            row.set_margin_bottom(6);
            row.set_margin_top(6);
            row.append(&image);
            row.append(&labels);
            item.set_child(Some(&row));
        }
    }

    fn on_search_changed(&self) {
        self.show_credentials(
            self.imp()
                .credential_page()
                .name()
                .or_else(|| self.selected_name())
                .as_deref(),
        );
    }

    fn reload(&self, selected_name: Option<&str>) {
        match keyring::all() {
            Ok(credentials) => {
                self.imp().credentials().replace(credentials);
            }
            Err(error) => {
                PrbErrorDialog::new(&error).present(Some(self));
            }
        }
        self.show_loaded(selected_name);
    }

    fn selected_name(&self) -> Option<String> {
        self.imp()
            .selection()
            .selected_item()
            .and_downcast::<gtk::StringObject>()
            .map(|item| item.string().to_string())
    }

    fn show_credential(&self, name: &str) {
        let credentials = self.imp().credentials().borrow();
        self.imp().credential_page().show_credential(
            credentials
                .iter()
                .find(|credential| credential.name() == name),
            credentials
                .iter()
                .filter(|credential| credential.name() != name)
                .map(|credential| credential.name().to_owned())
                .collect(),
        );
    }

    fn show_credentials(&self, selected_name: Option<&str>) {
        let mut names = Vec::new();
        for credential in self.imp().credentials().borrow().iter() {
            if credential.contains(&self.imp().search_entry().text()) {
                names.push(credential.name().to_owned());
            }
        }
        self.imp().set_reloading(true);
        self.imp().names().splice(
            0,
            self.imp().names().n_items(),
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        self.imp().selection().set_selected(
            names
                .iter()
                .position(|name| Some(name.as_str()) == selected_name)
                .map_or(gtk::INVALID_LIST_POSITION, |position| position as u32),
        );
        self.imp().set_reloading(false);
        self.imp().list_stack().set_visible_child_name(
            if names.is_empty() && !self.imp().search_entry().text().is_empty() {
                "no-results"
            } else {
                "list"
            },
        );
    }

    fn show_details(&self) {
        self.imp().split_view().set_show_content(true);
    }

    fn show_loaded(&self, selected_name: Option<&str>) {
        let name = selected_name
            .filter(|name| {
                self.imp()
                    .credentials()
                    .borrow()
                    .iter()
                    .any(|credential| credential.name() == *name)
            })
            .map(str::to_owned);
        self.imp().stack().set_visible_child_name(
            if self.imp().credentials().borrow().is_empty() {
                "empty"
            } else {
                "credentials"
            },
        );
        self.show_credentials(name.as_deref());
        match name {
            Some(name) => self.show_credential(&name),
            None => self
                .imp()
                .credential_page()
                .show_credential(None, Vec::new()),
        }
    }
}

impl Default for PrbKeyringDialog {
    fn default() -> Self {
        Object::new()
    }
}

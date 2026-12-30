use crate::controls::error::PrbErrorDialog;
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{
    config,
    postprocessing::{Argument, Error, Executable, Step},
    translation,
};
use std::{cell::RefCell, thread};
use strum::VariantArray;

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbArgumentDialog {
        args_row: adw::EntryRow,
        button: gtk::Button,
        error_label: gtk::Label,
        executable_row: adw::ComboRow,
        name_row: adw::EntryRow,
        original: RefCell<Option<String>>,
        step_row: adw::ComboRow,
    }

    impl PrbArgumentDialog {
        pub fn args_row(&self) -> &adw::EntryRow {
            &self.args_row
        }

        pub fn button(&self) -> &gtk::Button {
            &self.button
        }

        pub fn error_label(&self) -> &gtk::Label {
            &self.error_label
        }

        pub fn executable_row(&self) -> &adw::ComboRow {
            &self.executable_row
        }

        pub fn name_row(&self) -> &adw::EntryRow {
            &self.name_row
        }

        pub fn original(&self) -> Option<String> {
            self.original.borrow().clone()
        }

        pub fn set_original(&self, value: impl Into<String>) {
            self.original.replace(Some(value.into()));
        }

        pub fn step_row(&self) -> &adw::ComboRow {
            &self.step_row
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbArgumentDialog {
        type ParentType = adw::Dialog;
        type Type = super::PrbArgumentDialog;

        const NAME: &'static str = "PrbArgumentDialog";
    }

    impl AdwDialogImpl for PrbArgumentDialog {}

    impl ObjectImpl for PrbArgumentDialog {
        fn constructed(&self) {
            self.parent_constructed();
            let dialog = self.obj().clone();
            self.name_row.set_title(&translation::_g("Name"));
            self.name_row.set_activates_default(true);
            self.step_row.set_title(&translation::_g("Postprocessor"));
            let step_model = gtk::StringList::new(&[]);
            for step in Step::VARIANTS {
                step_model.append(&step.to_string());
            }
            self.step_row.set_model(Some(&step_model));
            self.executable_row
                .set_title(&translation::_g("Executable"));
            let executable_model = gtk::StringList::new(&[]);
            for executable in Executable::VARIANTS {
                executable_model.append(&executable.to_string());
            }
            self.executable_row.set_model(Some(&executable_model));
            self.args_row.set_title(&translation::_g("Arguments"));
            self.args_row.set_activates_default(true);
            self.name_row.connect_changed(clone!(
                #[weak]
                dialog,
                move |_| dialog.validate()
            ));
            self.step_row.connect_selected_notify(clone!(
                #[weak]
                dialog,
                move |_| dialog.validate()
            ));
            self.executable_row.connect_selected_notify(clone!(
                #[weak]
                dialog,
                move |_| dialog.validate()
            ));
            self.args_row.connect_changed(clone!(
                #[weak]
                dialog,
                move |_| dialog.validate()
            ));
            self.error_label.add_css_class("error");
            self.error_label.set_wrap(true);
            self.button.add_css_class("suggested-action");
            self.button.connect_clicked(clone!(
                #[weak]
                dialog,
                move |_| {
                    match config::postprocessing_options() {
                        Ok(mut options) => {
                            let argument = Argument::new(
                                dialog.imp().name_row().text().to_string(),
                                Step::VARIANTS
                                    .get(dialog.imp().step_row().selected() as usize)
                                    .copied()
                                    .unwrap_or_default(),
                                Executable::VARIANTS
                                    .get(dialog.imp().executable_row().selected() as usize)
                                    .copied()
                                    .unwrap_or_default(),
                                dialog.imp().args_row().text().to_string(),
                            );
                            if let Err(error) = match dialog.imp().original() {
                                Some(name) => options.update_argument(&name, argument),
                                None => options.add_argument(argument),
                            } {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&dialog));
                            } else if let Err(error) = config::set_postprocessing_options(options) {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&dialog));
                            } else {
                                dialog.close();
                            }
                        }
                        Err(error) => {
                            PrbErrorDialog::new(&error.to_string()).present(Some(&dialog))
                        }
                    }
                }
            ));
            let group = adw::PreferencesGroup::new();
            group.add(&self.name_row);
            group.add(&self.step_row);
            group.add(&self.executable_row);
            group.add(&self.args_row);
            let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
            content.set_margin_bottom(12);
            content.set_margin_end(12);
            content.set_margin_start(12);
            content.set_margin_top(12);
            content.append(&group);
            content.append(&self.error_label);
            let toolbar_view = adw::ToolbarView::new();
            let header_bar = adw::HeaderBar::new();
            header_bar.set_show_end_title_buttons(false);
            header_bar.set_show_start_title_buttons(false);
            let cancel_button = gtk::Button::with_label(&translation::_g("Cancel"));
            cancel_button.connect_clicked(clone!(
                #[weak]
                dialog,
                move |_| {
                    dialog.close();
                }
            ));
            header_bar.pack_start(&cancel_button);
            header_bar.pack_end(&self.button);
            toolbar_view.add_top_bar(&header_bar);
            toolbar_view.set_content(Some(&content));
            dialog.set_child(Some(&toolbar_view));
            dialog.set_default_widget(Some(&self.button));
            dialog.set_focus(Some(&self.name_row));
        }
    }

    impl WidgetImpl for PrbArgumentDialog {}

    #[derive(Debug, Default)]
    pub struct PrbPostprocessingPage {
        argument_rows: RefCell<Vec<adw::ActionRow>>,
        arguments_group: adw::PreferencesGroup,
    }

    impl PrbPostprocessingPage {
        pub fn add_argument_row(&self, row: adw::ActionRow) {
            self.argument_rows.borrow_mut().push(row);
        }

        pub fn take_argument_rows(&self) -> Vec<adw::ActionRow> {
            self.argument_rows.take()
        }

        pub fn arguments_group(&self) -> &adw::PreferencesGroup {
            &self.arguments_group
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbPostprocessingPage {
        type ParentType = adw::PreferencesPage;
        type Type = super::PrbPostprocessingPage;

        const NAME: &'static str = "PrbPostprocessingPage";
    }

    impl ObjectImpl for PrbPostprocessingPage {
        fn constructed(&self) {
            self.parent_constructed();
            let page = self.obj().clone();
            page.set_title(&translation::_g("Postprocessing"));
            page.set_icon_name(Some("wrench-symbolic"));
            let files_group = adw::PreferencesGroup::builder()
                .title(translation::_g("Files"))
                .build();
            match config::postprocessing_options() {
                Ok(options) => {
                    let threads_row = adw::SpinRow::with_range(
                        1.0,
                        thread::available_parallelism().map_or(1, |threads| threads.get()) as f64,
                        1.0,
                    );
                    threads_row.set_title(&translation::_g("FFmpeg Threads"));
                    threads_row.set_subtitle(&translation::_g(
                        "Limit how much of your processor is used while converting files.",
                    ));
                    threads_row.set_value(f64::from(options.threads()));
                    threads_row.connect_value_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_threads(row.value() as i32);
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&threads_row);
                    let metadata_row = adw::SwitchRow::builder()
                        .title(translation::_g("Embed Metadata"))
                        .subtitle(translation::_g(
                            "Save details such as the title and artist inside a file.",
                        ))
                        .build();
                    metadata_row.set_active(options.embed_metadata());
                    metadata_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_embed_metadata(row.is_active());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&metadata_row);
                    let source_data_row = adw::SwitchRow::builder()
                        .title(translation::_g("Remove Source Data"))
                        .subtitle(translation::_g(
                            "Delete details in a file's metadata that show where it came from, such as its web address.",
                        ))
                        .build();
                    source_data_row.set_active(options.remove_source_data());
                    source_data_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_remove_source_data(row.is_active());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&source_data_row);
                    let thumbnails_row = adw::ExpanderRow::builder()
                        .title(translation::_g("Embed Thumbnails"))
                        .subtitle(translation::_g(
                            "Add the cover image to a file, or save it separately if the file type cannot hold it.",
                        ))
                        .show_enable_switch(true)
                        .build();
                    thumbnails_row.set_enable_expansion(options.embed_thumbnails());
                    let crop_row = adw::SwitchRow::builder()
                        .title(translation::_g("Crop Audio Thumbnails"))
                        .subtitle(translation::_g(
                            "Trim the cover image of audio files into a square.",
                        ))
                        .build();
                    crop_row.set_active(options.crop_audio_thumbnails());
                    crop_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_crop_audio_thumbnails(row.is_active());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    thumbnails_row.add_row(&crop_row);
                    thumbnails_row.connect_enable_expansion_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_embed_thumbnails(row.enables_expansion());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&thumbnails_row);
                    let chapters_row = adw::SwitchRow::builder()
                        .title(translation::_g("Embed Chapters"))
                        .subtitle(translation::_g(
                            "Add chapter markers to a file so you can jump between sections.",
                        ))
                        .build();
                    chapters_row.set_active(options.embed_chapters());
                    chapters_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_embed_chapters(row.is_active());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&chapters_row);
                    let subtitles_row = adw::SwitchRow::builder()
                        .title(translation::_g("Embed Subtitles"))
                        .subtitle(translation::_g(
                            "Subtitles are saved as separate files when this is off or the file type cannot hold them.",
                        ))
                        .build();
                    subtitles_row.set_active(options.embed_subtitles());
                    subtitles_row.connect_active_notify(clone!(
                        #[weak]
                        page,
                        move |row| {
                            if let Err(error) =
                                config::postprocessing_options().and_then(|mut options| {
                                    options.set_embed_subtitles(row.is_active());
                                    config::set_postprocessing_options(options)
                                })
                            {
                                PrbErrorDialog::new(&error.to_string()).present(Some(&page));
                            }
                        }
                    ));
                    files_group.add(&subtitles_row);
                }
                Err(error) => {
                    glib::idle_add_local_once(clone!(
                        #[weak]
                        page,
                        move || PrbErrorDialog::new(&error.to_string()).present(Some(&page))
                    ));
                }
            }
            page.add(&files_group);
            self.arguments_group
                .set_title(&translation::_g("Arguments"));
            self.arguments_group.set_description(Some(&translation::_g(
                "Saved arguments can be chosen when adding a download.",
            )));
            let add_button = gtk::Button::from_icon_name("list-add-symbolic");
            add_button.set_tooltip_text(Some(&translation::_g("Add")));
            add_button.add_css_class("flat");
            add_button.connect_clicked(clone!(
                #[weak]
                page,
                move |_| {
                    let dialog = super::PrbArgumentDialog::new(None);
                    dialog.connect_closed(clone!(
                        #[weak]
                        page,
                        move |_| page.reload_arguments()
                    ));
                    dialog.present(Some(&page));
                }
            ));
            self.arguments_group.set_header_suffix(Some(&add_button));
            page.add(&self.arguments_group);
            page.reload_arguments();
        }
    }

    impl PreferencesPageImpl for PrbPostprocessingPage {}

    impl WidgetImpl for PrbPostprocessingPage {}
}

glib::wrapper! {
    pub struct PrbArgumentDialog(ObjectSubclass<imp::PrbArgumentDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

glib::wrapper! {
    pub struct PrbPostprocessingPage(ObjectSubclass<imp::PrbPostprocessingPage>)
        @extends adw::PreferencesPage, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PrbArgumentDialog {
    pub fn new(name: Option<&str>) -> Self {
        let this: Self = Object::builder().property("content-width", 400).build();
        if let Some(name) = name {
            this.set_title(&translation::_g("Edit Argument"));
            this.imp().button().set_label(&translation::_g("Save"));
            this.imp().set_original(name);
            if let Ok(options) = config::postprocessing_options()
                && let Some(argument) = options
                    .arguments()
                    .iter()
                    .find(|argument| argument.name() == name)
            {
                this.imp().name_row().set_text(argument.name());
                this.imp().step_row().set_selected(
                    Step::VARIANTS
                        .iter()
                        .position(|step| *step == argument.step())
                        .unwrap_or_default() as u32,
                );
                this.imp().executable_row().set_selected(
                    Executable::VARIANTS
                        .iter()
                        .position(|executable| *executable == argument.executable())
                        .unwrap_or_default() as u32,
                );
                this.imp().args_row().set_text(argument.args());
            }
        } else {
            this.set_title(&translation::_g("New Argument"));
            this.imp().button().set_label(&translation::_g("Add"));
        }
        this.validate();
        this
    }

    fn validate(&self) {
        let mut options = config::postprocessing_options().unwrap_or_default();
        let argument = Argument::new(
            self.imp().name_row().text().to_string(),
            Step::VARIANTS
                .get(self.imp().step_row().selected() as usize)
                .copied()
                .unwrap_or_default(),
            Executable::VARIANTS
                .get(self.imp().executable_row().selected() as usize)
                .copied()
                .unwrap_or_default(),
            self.imp().args_row().text().to_string(),
        );
        let result = match self.imp().original() {
            Some(name) => options.update_argument(&name, argument),
            None => options.add_argument(argument),
        };
        self.imp().button().set_sensitive(result.is_ok());
        let message = match result {
            Err(Error::EmptyArgs) => {
                translation::_g("The arguments of the argument cannot be empty")
            }
            Err(Error::EmptyName) => {
                if self.imp().original().is_none()
                    && self.imp().args_row().text().is_empty()
                    && self.imp().name_row().text().is_empty()
                {
                    String::new()
                } else {
                    translation::_g("The name of the argument cannot be empty")
                }
            }
            Err(Error::NameTaken) => translation::_g("An argument with that name already exists"),
            Err(Error::NotFound) => translation::_g("An argument with that name does not exist"),
            Ok(()) => String::new(),
        };
        self.imp().error_label().set_label(&message);
        self.imp().error_label().set_visible(!message.is_empty());
    }
}

impl PrbPostprocessingPage {
    pub fn new() -> Self {
        Self::default()
    }

    fn reload_arguments(&self) {
        for row in self.imp().take_argument_rows() {
            self.imp().arguments_group().remove(&row);
        }
        let options = config::postprocessing_options().unwrap_or_default();
        for argument in options.arguments() {
            let row = adw::ActionRow::builder()
                .use_markup(false)
                .title(argument.name())
                .subtitle(argument.to_argument_string())
                .build();
            let edit_button = gtk::Button::from_icon_name("document-edit-symbolic");
            edit_button.set_tooltip_text(Some(&translation::_g("Edit")));
            edit_button.set_valign(gtk::Align::Center);
            edit_button.add_css_class("flat");
            edit_button.connect_clicked(clone!(
                #[weak(rename_to = this)]
                self,
                #[strong(rename_to = name)]
                argument.name().to_owned(),
                move |_| {
                    let dialog = PrbArgumentDialog::new(Some(&name));
                    dialog.connect_closed(clone!(
                        #[weak]
                        this,
                        move |_| this.reload_arguments()
                    ));
                    dialog.present(Some(&this));
                }
            ));
            let remove_button = gtk::Button::from_icon_name("list-remove-symbolic");
            remove_button.set_tooltip_text(Some(&translation::_g("Remove")));
            remove_button.set_valign(gtk::Align::Center);
            remove_button.add_css_class("flat");
            remove_button.connect_clicked(clone!(
                #[weak(rename_to = this)]
                self,
                #[strong(rename_to = name)]
                argument.name().to_owned(),
                move |_| {
                    let dialog = adw::AlertDialog::new(
                        Some(&translation::_g("Remove Argument?")),
                        Some(&translation::_f(
                            "\"{0}\" will be permanently removed.",
                            &[&name],
                        )),
                    );
                    dialog.add_response("cancel", &translation::_g("Cancel"));
                    dialog.add_response("remove", &translation::_g("Remove"));
                    dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
                    dialog.set_default_response(Some("cancel"));
                    dialog.set_close_response("cancel");
                    let name = name.clone();
                    glib::spawn_future_local(clone!(
                        #[weak]
                        this,
                        async move {
                            if dialog.choose_future(Some(&this)).await == "remove" {
                                match config::postprocessing_options() {
                                    Ok(mut options) => {
                                        if let Err(error) = options.remove_argument(&name) {
                                            PrbErrorDialog::new(&error.to_string())
                                                .present(Some(&this));
                                        } else if let Err(error) =
                                            config::set_postprocessing_options(options)
                                        {
                                            PrbErrorDialog::new(&error.to_string())
                                                .present(Some(&this));
                                        }
                                    }
                                    Err(error) => {
                                        PrbErrorDialog::new(&error.to_string()).present(Some(&this))
                                    }
                                }
                                this.reload_arguments();
                            }
                        }
                    ));
                }
            ));
            row.add_suffix(&edit_button);
            row.add_suffix(&remove_button);
            self.imp().arguments_group().add(&row);
            self.imp().add_argument_row(row);
        }
        if options.arguments().is_empty() {
            let row = adw::ActionRow::builder()
                .title(translation::_g("No saved arguments"))
                .build();
            self.imp().arguments_group().add(&row);
            self.imp().add_argument_row(row);
        }
    }
}

impl Default for PrbPostprocessingPage {
    fn default() -> Self {
        Object::new()
    }
}

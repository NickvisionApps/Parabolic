use crate::controls::{
    error::ErrorAlert,
    number::NumberControl,
    settings::{SettingsDialogControllerRow, settings_view},
};
use block2::RcBlock;
use objc2::{
    DefinedClass, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSBorderType, NSBox, NSButton, NSColor,
    NSControlStateValueOff, NSControlStateValueOn, NSControlTextEditingDelegate, NSFont,
    NSGridCellPlacement, NSGridRow, NSGridRowAlignment, NSGridView, NSImage, NSLayoutAttribute,
    NSLayoutConstraintOrientation, NSLayoutPriorityDefaultLow, NSLineBreakMode, NSPopUpButton,
    NSScrollView, NSSegmentSwitchTracking, NSSegmentedControl, NSStackView, NSTableCellView,
    NSTableColumn, NSTableView, NSTableViewDataSource, NSTableViewDelegate, NSTextField,
    NSTextFieldDelegate, NSTitlePosition, NSUserInterfaceLayoutOrientation, NSView,
    NSViewController,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSIndexSet, NSNotification, NSObjectProtocol, NSRect, NSString,
    ns_string,
};
use parabolic_core::{
    config,
    postprocessing::{Argument, Error, Executable, Options, Step},
    translation,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    thread,
};
use strum::VariantArray;

#[derive(Debug)]
enum ArgumentsViewControllerSelection {
    New,
    Saved(String),
}

#[derive(Debug, Default)]
struct ArgumentsViewControllerIvars {
    args_field: OnceCell<Retained<NSTextField>>,
    error_label: OnceCell<Retained<NSTextField>>,
    error_row: OnceCell<Retained<NSGridRow>>,
    executable_popup: OnceCell<Retained<NSPopUpButton>>,
    list_control: OnceCell<Retained<NSSegmentedControl>>,
    name_field: OnceCell<Retained<NSTextField>>,
    options: RefCell<Options>,
    reloading: Cell<bool>,
    selection: RefCell<Option<ArgumentsViewControllerSelection>>,
    step_popup: OnceCell<Retained<NSPopUpButton>>,
    table_view: OnceCell<Retained<NSTableView>>,
}

#[derive(Debug, Default)]
pub struct Ivars {
    crop_audio_thumbnails_checkbox: OnceCell<Retained<NSButton>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = ArgumentsViewControllerIvars]
    #[derive(Debug)]
    struct ArgumentsViewController;

    unsafe impl NSObjectProtocol for ArgumentsViewController {}

    unsafe impl NSControlTextEditingDelegate for ArgumentsViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, _notification: &NSNotification) {
            self.save(false);
        }
    }

    unsafe impl NSTableViewDataSource for ArgumentsViewController {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn number_of_rows(&self, _table_view: &NSTableView) -> isize {
            (self.ivars().options.borrow().arguments().len() + usize::from(self.is_new())) as isize
        }
    }

    unsafe impl NSTableViewDelegate for ArgumentsViewController {
        #[unsafe(method(tableViewSelectionDidChange:))]
        fn selection_did_change(&self, _notification: &NSNotification) {
            if !self.ivars().reloading.get()
                && let Some(table_view) = self.ivars().table_view.get()
            {
                let row = table_view.selectedRow();
                let drafting = self.is_new();
                let selection = self.saved_selection(row as usize);
                if !drafting || selection.is_some() {
                    self.show(selection);
                }
                if drafting
                    && (row < 0 || (row as usize) < self.ivars().options.borrow().arguments().len())
                {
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
            let options = self.ivars().options.borrow();
            let argument = options.arguments().get(row as usize);
            let name_label = NSTextField::labelWithString(
                &NSString::from_str(
                    &argument
                        .map(|argument| argument.name().to_owned())
                        .or_else(|| {
                            self.ivars()
                                .name_field
                                .get()
                                .map(|field| field.stringValue().to_string())
                                .filter(|name| !name.is_empty())
                        })
                        .unwrap_or_else(|| translation::_g("New Argument")),
                ),
                self.mtm(),
            );
            let labels = NSStackView::stackViewWithViews(
                &NSArray::from_slice(&[&*name_label as &NSView]),
                self.mtm(),
            );
            labels.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
            labels.setAlignment(NSLayoutAttribute::Leading);
            labels.setSpacing(1.0);
            labels.setTranslatesAutoresizingMaskIntoConstraints(false);
            name_label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
            name_label.setContentCompressionResistancePriority_forOrientation(
                NSLayoutPriorityDefaultLow,
                NSLayoutConstraintOrientation::Horizontal,
            );
            if let Some(argument) = argument {
                let argument_label = NSTextField::labelWithString(
                    &NSString::from_str(&argument.to_argument_string()),
                    self.mtm(),
                );
                argument_label.setFont(Some(&NSFont::systemFontOfSize(
                    NSFont::smallSystemFontSize(),
                )));
                argument_label.setTextColor(Some(&NSColor::secondaryLabelColor()));
                argument_label.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
                argument_label.setContentCompressionResistancePriority_forOrientation(
                    NSLayoutPriorityDefaultLow,
                    NSLayoutConstraintOrientation::Horizontal,
                );
                labels.addArrangedSubview(&argument_label);
            }
            let cell = NSTableCellView::new(self.mtm());
            cell.addSubview(&labels);
            unsafe { cell.setTextField(Some(&name_label)) };
            for constraint in [
                labels
                    .centerYAnchor()
                    .constraintEqualToAnchor(&cell.centerYAnchor()),
                labels
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&cell.leadingAnchor(), 2.0),
                labels
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&cell.trailingAnchor(), -2.0),
            ] {
                constraint.setActive(true);
            }
            Some(Retained::into_super(cell))
        }
    }

    unsafe impl NSTextFieldDelegate for ArgumentsViewController {}

    impl ArgumentsViewController {
        #[unsafe(method(argumentChanged:))]
        fn argument_changed(&self, _sender: &NSPopUpButton) {
            self.save(false);
        }

        #[unsafe(method(done:))]
        fn done(&self, _sender: &NSButton) {
            if self.is_new() {
                self.save(true);
            }
            if !self.is_new()
                && let Some(presenter) = unsafe { self.presentingViewController() }
            {
                presenter.dismissViewController(self);
            }
        }

        #[unsafe(method(listSegmentClicked:))]
        fn list_segment_clicked(&self, sender: &NSSegmentedControl) {
            if sender.selectedSegment() == 0 {
                if self.is_new() {
                    self.save(true);
                }
                if !self.is_new() {
                    self.show(Some(ArgumentsViewControllerSelection::New));
                    self.reload_table();
                }
                if let Some(window) = self.view().window()
                    && let Some(name_field) = self.ivars().name_field.get()
                {
                    window.makeFirstResponder(Some(name_field));
                }
            } else if let Some(table_view) = self.ivars().table_view.get() {
                let row = table_view.selectedRow() as usize;
                let name = match &*self.ivars().selection.borrow() {
                    Some(ArgumentsViewControllerSelection::Saved(name)) => Some(name.clone()),
                    _ => None,
                };
                if let Some(name) = name
                    && let Some(window) = self.view().window()
                {
                    let alert = NSAlert::new(self.mtm());
                    alert.setMessageText(&NSString::from_str(&translation::_g("Remove Argument?")));
                    alert.setInformativeText(&NSString::from_str(&translation::_f(
                        "\"{0}\" will be permanently removed.",
                        &[&name],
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
                                match config::postprocessing_options() {
                                    Ok(mut options) => {
                                        if let Err(error) = options.remove_argument(&name) {
                                            ErrorAlert::new(error.to_string(), this.mtm()).run();
                                        } else if let Err(error) =
                                            config::set_postprocessing_options(options)
                                        {
                                            ErrorAlert::new(error.to_string(), this.mtm()).run();
                                        }
                                    }
                                    Err(error) => {
                                        ErrorAlert::new(error.to_string(), this.mtm()).run();
                                    }
                                }
                                this.show_row(row);
                            }
                        })),
                    );
                } else {
                    self.show_row(row);
                }
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            let table_view = NSTableView::new(self.mtm());
            let column = NSTableColumn::initWithIdentifier(
                NSTableColumn::alloc(self.mtm()),
                ns_string!("name"),
            );
            column.setWidth(150.0);
            table_view.addTableColumn(&column);
            table_view.setHeaderView(None);
            table_view.setRowHeight(36.0);
            unsafe { table_view.setDataSource(Some(ProtocolObject::from_ref(self))) };
            unsafe { table_view.setDelegate(Some(ProtocolObject::from_ref(self))) };
            let scroll_view = NSScrollView::new(self.mtm());
            scroll_view.setBorderType(NSBorderType::BezelBorder);
            scroll_view.setHasVerticalScroller(true);
            scroll_view.setDocumentView(Some(&table_view));
            let list_control = unsafe {
                NSSegmentedControl::segmentedControlWithImages_trackingMode_target_action(
                    &NSArray::from_retained_slice(
                        &[
                            (ns_string!("plus"), translation::_g("Add")),
                            (ns_string!("minus"), translation::_g("Remove")),
                        ]
                        .map(|(symbol, description)| {
                            NSImage::imageWithSystemSymbolName_accessibilityDescription(
                                symbol,
                                Some(&NSString::from_str(&description)),
                            )
                            .unwrap_or_default()
                        }),
                    ),
                    NSSegmentSwitchTracking::Momentary,
                    Some(target),
                    Some(sel!(listSegmentClicked:)),
                    self.mtm(),
                )
            };
            let [args_field, name_field] = [(); 2].map(|_| {
                let field = NSTextField::textFieldWithString(ns_string!(""), self.mtm());
                unsafe { field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                field
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                field
            });
            let [executable_popup, step_popup] = [(); 2].map(|_| {
                let popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                unsafe { popup.setTarget(Some(target)) };
                unsafe { popup.setAction(Some(sel!(argumentChanged:))) };
                popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                popup
            });
            for executable in Executable::VARIANTS {
                executable_popup.addItemWithTitle(&NSString::from_str(&executable.to_string()));
            }
            for step in Step::VARIANTS {
                step_popup.addItemWithTitle(&NSString::from_str(&step.to_string()));
            }
            let error_label = NSTextField::wrappingLabelWithString(ns_string!(""), self.mtm());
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
                        (translation::_g("Postprocessor:"), &step_popup),
                        (translation::_g("Executable:"), &executable_popup),
                        (translation::_g("Arguments:"), &args_field),
                        (String::new(), &error_label),
                    ]
                    .map(|(title, control)| {
                        NSArray::from_slice(&[
                            &*NSTextField::labelWithString(&NSString::from_str(&title), self.mtm())
                                as &NSView,
                            control,
                        ])
                    }),
                ),
                self.mtm(),
            );
            grid_view
                .columnAtIndex(0)
                .setXPlacement(NSGridCellPlacement::Trailing);
            grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
            grid_view.setRowSpacing(10.0);
            let error_row = grid_view.rowAtIndex(4);
            let form_box = NSBox::new(self.mtm());
            form_box.setTitlePosition(NSTitlePosition::NoTitle);
            let done_button = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(&translation::_g("Done")),
                    Some(target),
                    Some(sel!(done:)),
                    self.mtm(),
                )
            };
            done_button.setKeyEquivalent(ns_string!("\r"));
            let heading = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g("Postprocessing Arguments")),
                self.mtm(),
            );
            heading.setFont(Some(
                &NSFont::boldSystemFontOfSize(NSFont::systemFontSize()),
            ));
            let description = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g(
                    "Saved arguments can be chosen when adding a download.",
                )),
                self.mtm(),
            );
            let view = NSView::new(self.mtm());
            for subview in [
                &*heading as &NSView,
                &description,
                &scroll_view,
                &form_box,
                &grid_view,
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
                scroll_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&description.bottomAnchor(), 16.0),
                scroll_view
                    .leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
                scroll_view.widthAnchor().constraintEqualToConstant(160.0),
                scroll_view.heightAnchor().constraintEqualToConstant(240.0),
                form_box
                    .topAnchor()
                    .constraintEqualToAnchor(&scroll_view.topAnchor()),
                form_box
                    .bottomAnchor()
                    .constraintEqualToAnchor(&scroll_view.bottomAnchor()),
                form_box
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&scroll_view.trailingAnchor(), 12.0),
                form_box
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                grid_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&form_box.topAnchor(), 20.0),
                grid_view
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&form_box.leadingAnchor(), 20.0),
                grid_view
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&form_box.trailingAnchor(), -20.0),
                list_control
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&scroll_view.bottomAnchor(), 10.0),
                list_control
                    .leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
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
            self.ivars().args_field.get_or_init(|| args_field);
            self.ivars().error_label.get_or_init(|| error_label);
            self.ivars().error_row.get_or_init(|| error_row);
            self.ivars()
                .executable_popup
                .get_or_init(|| executable_popup);
            self.ivars().list_control.get_or_init(|| list_control);
            self.ivars().name_field.get_or_init(|| name_field);
            self.ivars().step_popup.get_or_init(|| step_popup);
            self.ivars().table_view.get_or_init(|| table_view);
            self.setView(&view);
            self.load_options();
            self.show(self.saved_selection(0));
            self.reload_table();
        }
    }
);

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct PostprocessingViewController;

    unsafe impl NSObjectProtocol for PostprocessingViewController {}

    impl PostprocessingViewController {
        #[unsafe(method(cropAudioThumbnailsChanged:))]
        fn crop_audio_thumbnails_changed(&self, sender: &NSButton) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_crop_audio_thumbnails(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(embedChaptersChanged:))]
        fn embed_chapters_changed(&self, sender: &NSButton) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_embed_chapters(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(embedMetadataChanged:))]
        fn embed_metadata_changed(&self, sender: &NSButton) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_embed_metadata(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(embedSubtitlesChanged:))]
        fn embed_subtitles_changed(&self, sender: &NSButton) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_embed_subtitles(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(embedThumbnailsChanged:))]
        fn embed_thumbnails_changed(&self, sender: &NSButton) {
            if let Some(checkbox) = self.ivars().crop_audio_thumbnails_checkbox.get() {
                checkbox.setEnabled(sender.state() == NSControlStateValueOn);
            }
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_embed_thumbnails(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::postprocessing_options() {
                Ok(options) => {
                    let crop_audio_thumbnails_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Crop Audio Thumbnails")),
                            Some(target),
                            Some(sel!(cropAudioThumbnailsChanged:)),
                            self.mtm(),
                        )
                    };
                    crop_audio_thumbnails_checkbox.setState(if options.crop_audio_thumbnails() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let embed_chapters_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Embed Chapters")),
                            Some(target),
                            Some(sel!(embedChaptersChanged:)),
                            self.mtm(),
                        )
                    };
                    embed_chapters_checkbox.setState(if options.embed_chapters() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let embed_metadata_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Embed Metadata")),
                            Some(target),
                            Some(sel!(embedMetadataChanged:)),
                            self.mtm(),
                        )
                    };
                    embed_metadata_checkbox.setState(if options.embed_metadata() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let embed_subtitles_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Embed Subtitles")),
                            Some(target),
                            Some(sel!(embedSubtitlesChanged:)),
                            self.mtm(),
                        )
                    };
                    embed_subtitles_checkbox.setState(if options.embed_subtitles() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let embed_thumbnails_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Embed Thumbnails")),
                            Some(target),
                            Some(sel!(embedThumbnailsChanged:)),
                            self.mtm(),
                        )
                    };
                    embed_thumbnails_checkbox.setState(if options.embed_thumbnails() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let remove_source_data_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Remove Source Data")),
                            Some(target),
                            Some(sel!(removeSourceDataChanged:)),
                            self.mtm(),
                        )
                    };
                    remove_source_data_checkbox.setState(if options.remove_source_data() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    crop_audio_thumbnails_checkbox.setEnabled(options.embed_thumbnails());
                    let threads_control = NumberControl::new(
                        options.threads(),
                        1..=thread::available_parallelism()
                            .map_or(1, |threads| threads.get() as i32),
                        1,
                        250.0,
                        self,
                        sel!(threadsChanged:),
                        self.mtm(),
                    );
                    let arguments_button = unsafe {
                        NSButton::buttonWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Arguments…")),
                            Some(target),
                            Some(sel!(showArguments:)),
                            self.mtm(),
                        )
                    };
                    self.setView(&settings_view(
                        &[
                            SettingsDialogControllerRow::new(
                                &threads_control,
                                Some(&NSTextField::labelWithString(
                                    &NSString::from_str(&translation::_g("FFmpeg Threads:")),
                                    self.mtm(),
                                )),
                                Some(translation::_g(
                                    "Limit how much of your processor is used while converting files.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &embed_metadata_checkbox,
                                None,
                                Some(translation::_g(
                                    "Save details such as the title and artist inside a file.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &remove_source_data_checkbox,
                                None,
                                Some(translation::_g(
                                    "Delete details in a file's metadata that show where it came from, such as its web address.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &embed_thumbnails_checkbox,
                                None,
                                Some(translation::_g(
                                    "Add the cover image to a file, or save it separately if the file type cannot hold it.",
                                )),
                            ),
                            SettingsDialogControllerRow::new_indented(
                                &crop_audio_thumbnails_checkbox,
                                Some(translation::_g(
                                    "Trim the cover image of audio files into a square.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &embed_chapters_checkbox,
                                None,
                                Some(translation::_g(
                                    "Add chapter markers to a file so you can jump between sections.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &embed_subtitles_checkbox,
                                None,
                                Some(translation::_g(
                                    "Subtitles are saved as separate files when this is off or the file type cannot hold them.",
                                )),
                            ),
                        ],
                        Some(&arguments_button),
                        self.mtm(),
                    ));
                    self.ivars()
                        .crop_audio_thumbnails_checkbox
                        .get_or_init(|| crop_audio_thumbnails_checkbox);
                }
                Err(error) => {
                    ErrorAlert::new(error.to_string(), self.mtm()).run();
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }

        #[unsafe(method(removeSourceDataChanged:))]
        fn remove_source_data_changed(&self, sender: &NSButton) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_remove_source_data(sender.state() == NSControlStateValueOn);
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(showArguments:))]
        fn show_arguments(&self, _sender: &NSButton) {
            self.presentViewControllerAsSheet(&ArgumentsViewController::new(self.mtm()));
        }

        #[unsafe(method(threadsChanged:))]
        fn threads_changed(&self, sender: &NumberControl) {
            if let Err(error) = config::postprocessing_options().and_then(|mut options| {
                options.set_threads(sender.value());
                config::set_postprocessing_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }
    }
);

impl ArgumentsViewController {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ArgumentsViewControllerIvars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn is_new(&self) -> bool {
        matches!(
            *self.ivars().selection.borrow(),
            Some(ArgumentsViewControllerSelection::New)
        )
    }

    fn load_options(&self) {
        match config::postprocessing_options() {
            Ok(options) => *self.ivars().options.borrow_mut() = options,
            Err(error) => ErrorAlert::new(error.to_string(), self.mtm()).run(),
        }
    }

    fn reload_table(&self) {
        if let Some(table_view) = self.ivars().table_view.get() {
            self.ivars().reloading.set(true);
            unsafe { table_view.deselectAll(None) };
            table_view.reloadData();
            if let Some(index) = match &*self.ivars().selection.borrow() {
                Some(ArgumentsViewControllerSelection::New) => {
                    Some(self.ivars().options.borrow().arguments().len())
                }
                Some(ArgumentsViewControllerSelection::Saved(name)) => self
                    .ivars()
                    .options
                    .borrow()
                    .arguments()
                    .iter()
                    .position(|a| a.name() == name),
                None => None,
            } {
                table_view.selectRowIndexes_byExtendingSelection(
                    &NSIndexSet::indexSetWithIndex(index),
                    false,
                );
                table_view.scrollRowToVisible(index as isize);
            }
            self.ivars().reloading.set(false);
        }
    }

    fn save(&self, completing: bool) {
        if let Some(args_field) = self.ivars().args_field.get()
            && let Some(error_label) = self.ivars().error_label.get()
            && let Some(error_row) = self.ivars().error_row.get()
            && let Some(executable_popup) = self.ivars().executable_popup.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(step_popup) = self.ivars().step_popup.get()
        {
            let previous_name = match &*self.ivars().selection.borrow() {
                Some(ArgumentsViewControllerSelection::New) => None,
                Some(ArgumentsViewControllerSelection::Saved(name)) => Some(name.clone()),
                None => return,
            };
            match config::postprocessing_options() {
                Ok(mut options) => {
                    let name = name_field.stringValue().to_string();
                    let argument = Argument::new(
                        name.clone(),
                        Step::VARIANTS
                            .get(step_popup.indexOfSelectedItem() as usize)
                            .copied()
                            .unwrap_or_default(),
                        Executable::VARIANTS
                            .get(executable_popup.indexOfSelectedItem() as usize)
                            .copied()
                            .unwrap_or_default(),
                        args_field.stringValue().to_string(),
                    );
                    let message = match if let Some(previous_name) = &previous_name {
                        options.update_argument(previous_name, argument)
                    } else {
                        options.add_argument(argument)
                    } {
                        Ok(()) => {
                            if let Err(error) = config::set_postprocessing_options(options) {
                                ErrorAlert::new(error.to_string(), self.mtm()).run();
                            } else {
                                *self.ivars().selection.borrow_mut() =
                                    Some(ArgumentsViewControllerSelection::Saved(name));
                                self.load_options();
                                self.reload_table();
                                self.update_list_control();
                            }
                            None
                        }
                        Err(Error::EmptyArgs) => {
                            (completing || previous_name.is_some()).then(|| {
                                translation::_g("The arguments of the argument cannot be empty")
                            })
                        }
                        Err(Error::EmptyName) => (completing || previous_name.is_some())
                            .then(|| translation::_g("The name of the argument cannot be empty")),
                        Err(Error::NameTaken) => {
                            Some(translation::_g("An argument with that name already exists"))
                        }
                        Err(Error::NotFound) => {
                            Some(translation::_g("An argument with that name does not exist"))
                        }
                    };
                    if self.is_new() {
                        self.reload_table();
                    }
                    error_row.setHidden(message.is_none());
                    error_label.setStringValue(&NSString::from_str(&message.unwrap_or_default()));
                }
                Err(error) => {
                    ErrorAlert::new(error.to_string(), self.mtm()).run();
                }
            };
        }
    }

    fn saved_selection(&self, row: usize) -> Option<ArgumentsViewControllerSelection> {
        self.ivars()
            .options
            .borrow()
            .arguments()
            .get(row)
            .map(|argument| ArgumentsViewControllerSelection::Saved(argument.name().to_owned()))
    }

    fn show(&self, selection: Option<ArgumentsViewControllerSelection>) {
        if let Some(args_field) = self.ivars().args_field.get()
            && let Some(error_row) = self.ivars().error_row.get()
            && let Some(executable_popup) = self.ivars().executable_popup.get()
            && let Some(name_field) = self.ivars().name_field.get()
            && let Some(step_popup) = self.ivars().step_popup.get()
        {
            let options = self.ivars().options.borrow();
            let argument = match &selection {
                Some(ArgumentsViewControllerSelection::Saved(name)) => {
                    options.arguments().iter().find(|a| a.name() == name)
                }
                _ => None,
            };
            args_field.setStringValue(&NSString::from_str(argument.map_or("", Argument::args)));
            name_field.setStringValue(&NSString::from_str(argument.map_or("", Argument::name)));
            executable_popup.selectItemAtIndex(
                Executable::VARIANTS
                    .iter()
                    .position(|e| argument.is_some_and(|a| a.executable() == *e))
                    .unwrap_or_default() as isize,
            );
            step_popup.selectItemAtIndex(
                Step::VARIANTS
                    .iter()
                    .position(|s| argument.is_some_and(|a| a.step() == *s))
                    .unwrap_or_default() as isize,
            );
            args_field.setEnabled(selection.is_some());
            executable_popup.setEnabled(selection.is_some());
            name_field.setEnabled(selection.is_some());
            step_popup.setEnabled(selection.is_some());
            error_row.setHidden(true);
        }
        *self.ivars().selection.borrow_mut() = selection;
        self.update_list_control();
    }

    fn show_row(&self, row: usize) {
        self.load_options();
        self.show(
            self.saved_selection(
                row.min(
                    self.ivars()
                        .options
                        .borrow()
                        .arguments()
                        .len()
                        .saturating_sub(1),
                ),
            ),
        );
        self.reload_table();
    }

    fn update_list_control(&self) {
        if let Some(list_control) = self.ivars().list_control.get() {
            list_control.setEnabled_forSegment(self.ivars().selection.borrow().is_some(), 1);
        }
    }
}

impl PostprocessingViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }
}

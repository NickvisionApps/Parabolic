use crate::error;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSBackingStoreType, NSButton, NSControlStateValueOff, NSControlStateValueOn,
    NSGridCellPlacement, NSGridRowAlignment, NSGridView, NSImage, NSPopUpButton, NSTextField,
    NSToolbar, NSToolbarDelegate, NSToolbarItem, NSView, NSViewController, NSWindow,
    NSWindowController, NSWindowDelegate, NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{
    NSArray, NSLocale, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string,
};
use parabolic_core::{config, translation, window::Theme};
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    aria2_tab_view_controller: OnceCell<Retained<NSViewController>>,
    discovery_tab_view_controller: OnceCell<Retained<NSViewController>>,
    downloads_tab_view_controller: OnceCell<Retained<NSViewController>>,
    extractor_tab_view_controller: OnceCell<Retained<NSViewController>>,
    history_tab_view_controller: OnceCell<Retained<NSViewController>>,
    postprocessing_tab_view_controller: OnceCell<Retained<NSViewController>>,
    translation_tab_view_controller: OnceCell<Retained<NSViewController>>,
    updates_tab_view_controller: OnceCell<Retained<NSViewController>>,
    window_tab_view_controller: OnceCell<Retained<NSViewController>>,
}

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct SettingsDialogController;

    unsafe impl NSObjectProtocol for SettingsDialogController {}

    unsafe impl NSToolbarDelegate for SettingsDialogController {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool
        ) -> Option<Retained<NSToolbarItem>> {
            let target: &AnyObject = self;
            let item = if identifier == ns_string!("aria2") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("aria2")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("apple.terminal.on.rectangle"),
                        Some(&NSString::from_str(&translation::_g("aria2"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("discovery") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Discovery")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("magnifyingglass"),
                        Some(&NSString::from_str(&translation::_g("Discovery"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("downloads") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Downloads")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("square.and.arrow.down"),
                        Some(&NSString::from_str(&translation::_g("Downloads"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("extractor") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Extractor")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("puzzlepiece.extension"),
                        Some(&NSString::from_str(&translation::_g("Extractor"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("history") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("History")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("clock"),
                        Some(&NSString::from_str(&translation::_g("History"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("postprocessing") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Postprocessing")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("wrench.and.screwdriver"),
                        Some(&NSString::from_str(&translation::_g("Postprocessing"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("translation") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Translation")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("translate"),
                        Some(&NSString::from_str(&translation::_g("Translation"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("updates") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Updates")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("arrow.trianglehead.2.clockwise.rotate.90"),
                        Some(&NSString::from_str(&translation::_g("Updates"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("window") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Window")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("interface.window"),
                        Some(&NSString::from_str(&translation::_g("Window"))),
                    ).as_deref()
                );
                Some(item)
            } else {
                None
            };
            if let Some(item) = &item {
                unsafe { item.setTarget(Some(target)) };
                unsafe { item.setAction(Some(sel!(selectTab:))) };
            }
            item
        }

        #[unsafe(method_id(toolbarSelectableItemIdentifiers:))]
        fn selectable_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }
    }

    unsafe impl NSWindowDelegate for SettingsDialogController {}

    impl SettingsDialogController {
        #[unsafe(method(allowPreviewUpdatesChanged:))]
        fn allow_preview_updates_changed(&self, sender: &NSButton) {
            match config::update_options() {
                Ok(mut options) => {
                    options.set_allow_preview_updates(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_update_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(automaticallyCheckForUpdatesChanged:))]
        fn automatically_check_for_updates_changed(&self, sender: &NSButton) {
            match config::update_options() {
                Ok(mut options) => {
                    options.set_automatically_check_for_updates(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_update_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(languageChanged:))]
        fn language_changed(&self, sender: &NSPopUpButton) {
            match config::translation_options() {
                Ok(mut options) => {
                    let index = sender.indexOfSelectedItem();
                    options.set_language(if index <= 0 {
                        translation::FOLLOW_SYSTEM_LANGUAGE
                    } else {
                        translation::available_languages()
                            .get((index - 1) as usize)
                            .map(String::as_str)
                            .unwrap_or(translation::FOLLOW_SYSTEM_LANGUAGE)
                    });
                    if let Err(error) = config::set_translation_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(selectTab:))]
        fn select_tab(&self, sender: &NSToolbarItem) {
            if let Some(window) = self.window() {
                let identifier = &*sender.itemIdentifier();
                let view_controller = if identifier == ns_string!("aria2") {
                    self.ivars()
                        .aria2_tab_view_controller
                        .get_or_init(|| self.aria2_tab_view_controller())
                } else if identifier == ns_string!("discovery") {
                    self.ivars()
                        .discovery_tab_view_controller
                        .get_or_init(|| self.discovery_tab_view_controller())
                } else if identifier == ns_string!("downloads") {
                    self.ivars()
                        .downloads_tab_view_controller
                        .get_or_init(|| self.downloads_tab_view_controller())
                } else if identifier == ns_string!("extractor") {
                    self.ivars()
                        .extractor_tab_view_controller
                        .get_or_init(|| self.extractor_tab_view_controller())
                } else if identifier == ns_string!("history") {
                    self.ivars()
                        .history_tab_view_controller
                        .get_or_init(|| self.history_tab_view_controller())
                } else if identifier == ns_string!("postprocessing") {
                    self.ivars()
                        .postprocessing_tab_view_controller
                        .get_or_init(|| self.postprocessing_tab_view_controller())
                } else if identifier == ns_string!("translation") {
                    self.ivars()
                        .translation_tab_view_controller
                        .get_or_init(|| self.translation_tab_view_controller())
                } else if identifier == ns_string!("updates") {
                    self.ivars()
                        .updates_tab_view_controller
                        .get_or_init(|| self.updates_tab_view_controller())
                } else if identifier == ns_string!("window") {
                    self.ivars()
                        .window_tab_view_controller
                        .get_or_init(|| self.window_tab_view_controller())
                } else {
                    return;
                };
                window.setTitle(&sender.label());
                window.setContentViewController(Some(view_controller));
            }
        }

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, sender: &NSPopUpButton) {
            match config::window_options() {
                Ok(mut options) => {
                    let app = NSApplication::sharedApplication(self.mtm());
                    let theme = match sender.indexOfSelectedItem() {
                        0 => {
                            app.setAppearance(NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref());
                            Theme::Light
                        }
                        1 => {
                            app.setAppearance(NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }).as_deref());
                            Theme::Dark
                        }
                        _ => {
                            app.setAppearance(None);
                            Theme::System
                        }
                    };
                    options.set_theme(theme);
                    if let Err(error) = config::set_window_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }
    }
);

impl SettingsDialogController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(700.0, 150.0)),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(&translation::_g("Window")));
        window.setToolbarStyle(NSWindowToolbarStyle::Preference);
        window.setContentMinSize(NSSize::new(700.0, 150.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        window.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("SettingsToolbar"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        toolbar.setSelectedItemIdentifier(Some(ns_string!("window")));
        window.setToolbar(Some(&toolbar));
        let window_tab_view_controller = this
            .ivars()
            .window_tab_view_controller
            .get_or_init(|| this.window_tab_view_controller());
        window.setContentViewController(Some(window_tab_view_controller));
        this
    }

    fn aria2_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::aria2_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn discovery_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::discovery_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn downloads_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::download_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn extractor_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::extractor_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn history_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::history_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn postprocessing_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::postprocessing_options() {
            Ok(options) => NSView::new(self.mtm()),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn translation_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::translation_options() {
            Ok(options) => {
                let language_label = NSTextField::labelWithString(
                    &NSString::from_str(&translation::_g("Language:")),
                    self.mtm(),
                );
                let language_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                language_popup.addItemWithTitle(&NSString::from_str(&translation::_g("System")));
                for language in translation::available_languages() {
                    let language_str = NSString::from_str(language);
                    let title = NSLocale::localeWithLocaleIdentifier(&language_str)
                        .localizedStringForLocaleIdentifier(&language_str);
                    language_popup.addItemWithTitle(if title.is_empty() {
                        &language_str
                    } else {
                        &title
                    });
                }
                language_popup.selectItemAtIndex(
                    if options.language() == translation::FOLLOW_SYSTEM_LANGUAGE {
                        0
                    } else {
                        translation::available_languages()
                            .iter()
                            .position(|language| language == options.language())
                            .map(|index| (index + 1) as isize)
                            .unwrap_or(0)
                    },
                );
                unsafe { language_popup.setTarget(Some(target)) };
                unsafe { language_popup.setAction(Some(sel!(languageChanged:))) };
                let grid_view = NSGridView::gridViewWithViews(
                    &NSArray::from_slice(&[&*NSArray::from_slice(&[
                        &language_label as &NSView,
                        &language_popup as &NSView,
                    ])]),
                    self.mtm(),
                );
                grid_view
                    .columnAtIndex(0)
                    .setXPlacement(NSGridCellPlacement::Trailing);
                grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
                Retained::into_super(grid_view)
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn updates_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::update_options() {
            Ok(options) => {
                let automatically_check_for_updates_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Automatically Check for Updates")),
                        Some(target),
                        Some(sel!(automaticallyCheckForUpdatesChanged:)),
                        self.mtm(),
                    )
                };
                automatically_check_for_updates_checkbox.setState(
                    if options.automatically_check_for_updates() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    },
                );
                let allow_preview_updates_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Allow Preview Updates")),
                        Some(target),
                        Some(sel!(allowPreviewUpdatesChanged:)),
                        self.mtm(),
                    )
                };
                allow_preview_updates_checkbox.setState(if options.allow_preview_updates() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let grid_view = NSGridView::gridViewWithViews(
                    &NSArray::from_slice(&[
                        &*NSArray::from_slice(&[
                            &automatically_check_for_updates_checkbox as &NSView
                        ]),
                        &*NSArray::from_slice(&[&allow_preview_updates_checkbox as &NSView]),
                    ]),
                    self.mtm(),
                );
                grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
                Retained::into_super(grid_view)
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn window_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        self.wrap_view(match config::window_options() {
            Ok(options) => {
                let theme_label = NSTextField::labelWithString(
                    &NSString::from_str(&translation::_g("Theme:")),
                    self.mtm(),
                );
                let theme_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("Light")));
                theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("Dark")));
                theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("System")));
                theme_popup.selectItemAtIndex(match options.theme() {
                    Theme::Light => 0,
                    Theme::Dark => 1,
                    Theme::System => 2,
                });
                unsafe { theme_popup.setTarget(Some(target)) };
                unsafe { theme_popup.setAction(Some(sel!(themeChanged:))) };
                let grid_view = NSGridView::gridViewWithViews(
                    &NSArray::from_slice(&[&*NSArray::from_slice(&[
                        &theme_label as &NSView,
                        &theme_popup as &NSView,
                    ])]),
                    self.mtm(),
                );
                grid_view
                    .columnAtIndex(0)
                    .setXPlacement(NSGridCellPlacement::Trailing);
                grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
                Retained::into_super(grid_view)
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                NSView::new(self.mtm())
            }
        })
    }

    fn wrap_view(&self, view: Retained<NSView>) -> Retained<NSViewController> {
        let root_view = NSView::new(self.mtm());
        view.setTranslatesAutoresizingMaskIntoConstraints(false);
        root_view.addSubview(&view);
        view.centerXAnchor()
            .constraintEqualToAnchor(&root_view.centerXAnchor())
            .setActive(true);
        view.topAnchor()
            .constraintEqualToAnchor_constant(&root_view.topAnchor(), 20.0)
            .setActive(true);
        view.bottomAnchor()
            .constraintLessThanOrEqualToAnchor_constant(&root_view.bottomAnchor(), -20.0)
            .setActive(true);
        let view_controller = NSViewController::new(self.mtm());
        view_controller.setView(&root_view);
        view_controller
    }
}

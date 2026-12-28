use crate::error;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSBackingStoreType, NSButton, NSColor, NSControl, NSControlStateValueOff,
    NSControlStateValueOn, NSControlTextEditingDelegate, NSFont, NSGridCell, NSGridCellPlacement,
    NSGridRowAlignment, NSGridView, NSImage, NSMenu, NSMenuItem, NSPathControl,
    NSPathControlDelegate, NSPathStyle, NSPopUpButton, NSStackView, NSStepper, NSTextField,
    NSTextFieldDelegate, NSToolbar, NSToolbarDelegate, NSToolbarItem,
    NSUserInterfaceItemIdentification, NSView, NSViewController, NSWindow, NSWindowController,
    NSWindowDelegate, NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{
    NSArray, NSEdgeInsets, NSLocale, NSNotification, NSObjectProtocol, NSPoint, NSRect, NSSize,
    NSString, NSURL, ns_string,
};
use parabolic_core::{audio, config, cookies, subtitle, translation, video, window::Theme};
use std::{cell::OnceCell, ops::RangeInclusive};

#[derive(Debug, Default)]
pub struct Ivars {
    aria2_tab_view_controller: OnceCell<Retained<NSViewController>>,
    cookies_path_control: OnceCell<Retained<NSPathControl>>,
    discovery_tab_view_controller: OnceCell<Retained<NSViewController>>,
    downloads_tab_view_controller: OnceCell<Retained<NSViewController>>,
    extractor_tab_view_controller: OnceCell<Retained<NSViewController>>,
    history_tab_view_controller: OnceCell<Retained<NSViewController>>,
    max_connections_view: OnceCell<Retained<NSStackView>>,
    min_split_size_view: OnceCell<Retained<NSStackView>>,
    postprocessing_tab_view_controller: OnceCell<Retained<NSViewController>>,
    speed_limit_view: OnceCell<Retained<NSStackView>>,
    translation_tab_view_controller: OnceCell<Retained<NSViewController>>,
    updates_tab_view_controller: OnceCell<Retained<NSViewController>>,
    window_tab_view_controller: OnceCell<Retained<NSViewController>>,
}

#[derive(Debug)]
struct SettingsDialogControllerRow<'a> {
    control: &'a NSView,
    label: Option<&'a NSTextField>,
    subtitle: Option<String>,
}

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct SettingsDialogController;

    unsafe impl NSObjectProtocol for SettingsDialogController {}

    unsafe impl NSControlTextEditingDelegate for SettingsDialogController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
                && let Some(identifier) = field.identifier()
            {
                if *identifier == *ns_string!("discoveryArguments") {
                    match config::discovery_options() {
                        Ok(mut options) => {
                            options.set_ytdlp_arguments(field.stringValue().to_string());
                            if let Err(error) = config::set_discovery_options(options) {
                                error::show_error_alert(error.to_string(), self.mtm());
                            }
                        }
                        Err(error) => {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    };
                } else if *identifier == *ns_string!("downloadArguments") {
                    match config::download_options() {
                        Ok(mut options) => {
                            options.set_ytdlp_arguments(field.stringValue().to_string());
                            if let Err(error) = config::set_download_options(options) {
                                error::show_error_alert(error.to_string(), self.mtm());
                            }
                        }
                        Err(error) => {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    };
                } else if *identifier == *ns_string!("proxyUrl") {
                    match config::extractor_options() {
                        Ok(mut options) => {
                            options.set_proxy_url(field.stringValue().to_string());
                            if let Err(error) = config::set_extractor_options(options) {
                                error::show_error_alert(error.to_string(), self.mtm());
                            }
                        }
                        Err(error) => {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    };
                } else if let Ok(value) = field.stringValue().to_string().parse::<i32>()
                    && let Some(number_view) = unsafe { field.superview() }
                {
                    for view in number_view.subviews() {
                        if let Ok(stepper) = view.downcast::<NSStepper>()
                            && (stepper.minValue()..=stepper.maxValue())
                                .contains(&f64::from(value))
                        {
                            stepper.setIntValue(value);
                            self.save_number(&identifier, value);
                        }
                    }
                }
            }
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn control_text_did_end_editing(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
                && let Some(number_view) = unsafe { field.superview() }
            {
                for view in number_view.subviews() {
                    if let Ok(stepper) = view.downcast::<NSStepper>() {
                        field.setStringValue(&NSString::from_str(&stepper.intValue().to_string()));
                    }
                }
            }
        }
    }

    unsafe impl NSPathControlDelegate for SettingsDialogController {
        #[unsafe(method(pathControl:willPopUpMenu:))]
        fn path_control_will_pop_up_menu(&self, _path_control: &NSPathControl, menu: &NSMenu) {
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(self.mtm()),
                    &NSString::from_str(&translation::_g("Clear")),
                    Some(sel!(clearCookiesFile:)),
                    ns_string!(""),
                )
            };
            unsafe { item.setTarget(Some(self)) };
            menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            menu.addItem(&item);
        }
    }

    unsafe impl NSTextFieldDelegate for SettingsDialogController {}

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
                    options.set_automatically_check_for_updates(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_update_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(clearCookiesFile:))]
        fn clear_cookies_file(&self, _sender: &NSMenuItem) {
            if let Some(path_control) = self.ivars().cookies_path_control.get() {
                path_control.setURL(None);
                unsafe {
                    path_control.sendAction_to(Some(sel!(cookiesFileChanged:)), Some(self))
                };
            }
        }

        #[unsafe(method(cookiesBrowserChanged:))]
        fn cookies_browser_changed(&self, sender: &NSPopUpButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_cookies_browser(match sender.indexOfSelectedItem() {
                        1 => cookies::Browser::Brave,
                        2 => cookies::Browser::Chrome,
                        3 => cookies::Browser::Chromium,
                        4 => cookies::Browser::Edge,
                        5 => cookies::Browser::Firefox,
                        6 => cookies::Browser::Opera,
                        7 => cookies::Browser::Vivaldi,
                        8 => cookies::Browser::Whale,
                        _ => cookies::Browser::None,
                    });
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(cookiesFileChanged:))]
        fn cookies_file_changed(&self, sender: &NSPathControl) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_cookies_path(
                        sender
                            .URL()
                            .and_then(|url| url.path())
                            .map(|path| path.to_string())
                            .unwrap_or_default(),
                    );
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(flattenPlaylistsChanged:))]
        fn flatten_playlists_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_flatten_playlists(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(includeAutoGeneratedSubtitlesChanged:))]
        fn include_auto_generated_subtitles_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_include_auto_generated_subtitles(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(includeMediaIdInTitleChanged:))]
        fn include_media_id_in_title_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_include_media_id_in_title(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(includeSuperResolutionsChanged:))]
        fn include_super_resolutions_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_include_super_resolutions(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_discovery_options(options) {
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

        #[unsafe(method(limitCharactersChanged:))]
        fn limit_characters_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_limit_characters(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(limitDownloadSpeedChanged:))]
        fn limit_download_speed_changed(&self, sender: &NSButton) {
            if let Some(number_view) = self.ivars().speed_limit_view.get() {
                let mut value = None;
                for view in number_view.subviews() {
                    if let Ok(control) = view.downcast::<NSControl>() {
                        control.setEnabled(sender.state() == NSControlStateValueOn);
                        value = Some(control.intValue());
                    }
                }
                match config::extractor_options() {
                    Ok(mut options) => {
                        options.set_speed_limit(
                            value.filter(|_| sender.state() == NSControlStateValueOn),
                        );
                        if let Err(error) = config::set_extractor_options(options) {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    }
                    Err(error) => {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                };
            }
        }

        #[unsafe(method(numberStepperChanged:))]
        fn number_stepper_changed(&self, sender: &NSStepper) {
            if let Some(identifier) = sender.identifier()
                && let Some(number_view) = unsafe { sender.superview() }
            {
                for view in number_view.subviews() {
                    if let Ok(field) = view.downcast::<NSTextField>() {
                        field.setStringValue(&NSString::from_str(&sender.intValue().to_string()));
                    }
                }
                self.save_number(&identifier, sender.intValue());
            }
        }

        #[unsafe(method(overwriteExistingFilesChanged:))]
        fn overwrite_existing_files_changed(&self, sender: &NSButton) {
            match config::download_options() {
                Ok(mut options) => {
                    options.set_overwrite_existing_files(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_download_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preferredAudioCodecChanged:))]
        fn preferred_audio_codec_changed(&self, sender: &NSPopUpButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_preferred_audio_codec(match sender.indexOfSelectedItem() {
                        1 => audio::Codec::Flac,
                        2 => audio::Codec::Wav,
                        3 => audio::Codec::Opus,
                        4 => audio::Codec::Aac,
                        5 => audio::Codec::Mp3,
                        _ => audio::Codec::Any,
                    });
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preferredFrameRateChanged:))]
        fn preferred_frame_rate_changed(&self, sender: &NSPopUpButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_preferred_frame_rate(match sender.indexOfSelectedItem() {
                        1 => video::FrameRate::Fps24,
                        2 => video::FrameRate::Fps30,
                        3 => video::FrameRate::Fps60,
                        _ => video::FrameRate::Any,
                    });
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preferredSubtitleFormatChanged:))]
        fn preferred_subtitle_format_changed(&self, sender: &NSPopUpButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_preferred_subtitle_format(match sender.indexOfSelectedItem() {
                        1 => subtitle::Type::Vtt,
                        2 => subtitle::Type::Srt,
                        3 => subtitle::Type::Ass,
                        4 => subtitle::Type::Lrc,
                        _ => subtitle::Type::Any,
                    });
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preferredVideoCodecChanged:))]
        fn preferred_video_codec_changed(&self, sender: &NSPopUpButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_preferred_video_codec(match sender.indexOfSelectedItem() {
                        1 => video::Codec::H265,
                        2 => video::Codec::Vp9,
                        3 => video::Codec::Av01,
                        4 => video::Codec::H264,
                        _ => video::Codec::Any,
                    });
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preventSuspendChanged:))]
        fn prevent_suspend_changed(&self, sender: &NSButton) {
            match config::download_options() {
                Ok(mut options) => {
                    options.set_prevent_suspend(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_download_options(options) {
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
                let frame = window.frame();
                let view = view_controller.view();
                let content_size = NSSize::new(
                    window.contentRectForFrameRect(frame).size.width,
                    view.fittingSize()
                        .height
                        .max(window.contentMinSize().height),
                );
                let height = window
                    .frameRectForContentRect(NSRect::new(NSPoint::new(0.0, 0.0), content_size))
                    .size
                    .height;
                window.setTitle(&sender.label());
                window.setContentView(Some(&NSView::new(self.mtm())));
                window.setFrame_display_animate(
                    NSRect::new(
                        NSPoint::new(frame.origin.x, frame.origin.y + frame.size.height - height),
                        NSSize::new(frame.size.width, height),
                    ),
                    true,
                    true,
                );
                view.setFrameSize(content_size);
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

        #[unsafe(method(translateMetadataChanged:))]
        fn translate_metadata_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_translate_metadata_and_chapters(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(useAriaChanged:))]
        fn use_aria_changed(&self, sender: &NSButton) {
            match config::aria2_options() {
                Ok(mut options) => {
                    options.set_use_aria(sender.state() == NSControlStateValueOn);
                    for number_view in [
                        self.ivars().max_connections_view.get(),
                        self.ivars().min_split_size_view.get(),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        for view in number_view.subviews() {
                            if let Ok(control) = view.downcast::<NSControl>() {
                                control.setEnabled(options.use_aria());
                            }
                        }
                    }
                    if let Err(error) = config::set_aria2_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(useDearrowChanged:))]
        fn use_dearrow_changed(&self, sender: &NSButton) {
            match config::discovery_options() {
                Ok(mut options) => {
                    options.set_use_dearrow(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_discovery_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(usePartFilesChanged:))]
        fn use_part_files_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_use_part_files(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(useSponsorblockChanged:))]
        fn use_sponsorblock_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_use_sponsorblock(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_extractor_options(options) {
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

impl<'a> SettingsDialogControllerRow<'a> {
    fn new(control: &'a NSView, label: Option<&'a NSTextField>, subtitle: Option<String>) -> Self {
        Self {
            control,
            label,
            subtitle,
        }
    }

    fn control(&self) -> &'a NSView {
        self.control
    }

    fn label(&self) -> Option<&'a NSTextField> {
        self.label
    }

    fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }
}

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
        match config::aria2_options() {
            Ok(options) => {
                let use_aria_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Use aria2c")),
                        Some(target),
                        Some(sel!(useAriaChanged:)),
                        self.mtm(),
                    )
                };
                use_aria_checkbox.setState(if options.use_aria() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let max_connections_view = self.ivars().max_connections_view.get_or_init(|| {
                    self.number_view(
                        ns_string!("maxConnections"),
                        options.max_connections_per_server(),
                        1..=16,
                        1,
                        90.0,
                    )
                });
                let min_split_size_view = self.ivars().min_split_size_view.get_or_init(|| {
                    self.number_view(
                        ns_string!("minSplitSize"),
                        options.min_split_size(),
                        1..=1024,
                        1,
                        90.0,
                    )
                });
                for number_view in [max_connections_view, min_split_size_view] {
                    for view in number_view.subviews() {
                        if let Ok(control) = view.downcast::<NSControl>() {
                            control.setEnabled(options.use_aria());
                        }
                    }
                }
                let max_connections_label = NSTextField::labelWithString(
                    &NSString::from_str(&translation::_g("Max Connections per Server:")),
                    self.mtm(),
                );
                let min_split_size_label = NSTextField::labelWithString(
                    &NSString::from_str(&translation::_g("Minimum Split Size (MiB):")),
                    self.mtm(),
                );
                let label_width = max_connections_label
                    .intrinsicContentSize()
                    .width
                    .max(min_split_size_label.intrinsicContentSize().width);
                let [max_connections_row, min_split_size_row] = [
                    (&max_connections_label, max_connections_view),
                    (&min_split_size_label, min_split_size_view),
                ]
                .map(|(label, number_view)| {
                    label
                        .widthAnchor()
                        .constraintEqualToConstant(label_width)
                        .setActive(true);
                    let row = NSStackView::stackViewWithViews(
                        &NSArray::from_slice(&[label as &NSView, number_view]),
                        self.mtm(),
                    );
                    row.setEdgeInsets(NSEdgeInsets {
                        bottom: 0.0,
                        left: 22.0,
                        right: 0.0,
                        top: 0.0,
                    });
                    row
                });
                self.wrap_view(&[
                    SettingsDialogControllerRow::new(
                        &use_aria_checkbox,
                        None,
                        Some(translation::_g(
                            "Download with aria2c, which can be faster in some regions.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &max_connections_row,
                        None,
                        Some(translation::_g(
                            "The most connections opened to one server at once.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &min_split_size_row,
                        None,
                        Some(translation::_g(
                            "Files smaller than twice this size are not split.",
                        )),
                    ),
                ])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn discovery_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::discovery_options() {
            Ok(options) => {
                let preferred_video_codec_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                for value in [
                    video::Codec::Any,
                    video::Codec::H265,
                    video::Codec::Vp9,
                    video::Codec::Av01,
                    video::Codec::H264,
                ] {
                    preferred_video_codec_popup
                        .addItemWithTitle(&NSString::from_str(&value.to_string()));
                }
                preferred_video_codec_popup.selectItemAtIndex(
                    match options.preferred_video_codec() {
                        video::Codec::Any => 0,
                        video::Codec::H265 => 1,
                        video::Codec::Vp9 => 2,
                        video::Codec::Av01 => 3,
                        video::Codec::H264 => 4,
                    },
                );
                unsafe { preferred_video_codec_popup.setTarget(Some(target)) };
                unsafe {
                    preferred_video_codec_popup.setAction(Some(sel!(preferredVideoCodecChanged:)))
                };
                preferred_video_codec_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let preferred_audio_codec_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                for value in [
                    audio::Codec::Any,
                    audio::Codec::Flac,
                    audio::Codec::Wav,
                    audio::Codec::Opus,
                    audio::Codec::Aac,
                    audio::Codec::Mp3,
                ] {
                    preferred_audio_codec_popup
                        .addItemWithTitle(&NSString::from_str(&value.to_string()));
                }
                preferred_audio_codec_popup.selectItemAtIndex(
                    match options.preferred_audio_codec() {
                        audio::Codec::Any => 0,
                        audio::Codec::Flac => 1,
                        audio::Codec::Wav => 2,
                        audio::Codec::Opus => 3,
                        audio::Codec::Aac => 4,
                        audio::Codec::Mp3 => 5,
                    },
                );
                unsafe { preferred_audio_codec_popup.setTarget(Some(target)) };
                unsafe {
                    preferred_audio_codec_popup.setAction(Some(sel!(preferredAudioCodecChanged:)))
                };
                preferred_audio_codec_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let preferred_frame_rate_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                for value in [
                    video::FrameRate::Any,
                    video::FrameRate::Fps24,
                    video::FrameRate::Fps30,
                    video::FrameRate::Fps60,
                ] {
                    preferred_frame_rate_popup
                        .addItemWithTitle(&NSString::from_str(&value.to_string()));
                }
                preferred_frame_rate_popup.selectItemAtIndex(
                    match options.preferred_frame_rate() {
                        video::FrameRate::Any => 0,
                        video::FrameRate::Fps24 => 1,
                        video::FrameRate::Fps30 => 2,
                        video::FrameRate::Fps60 => 3,
                    },
                );
                unsafe { preferred_frame_rate_popup.setTarget(Some(target)) };
                unsafe {
                    preferred_frame_rate_popup.setAction(Some(sel!(preferredFrameRateChanged:)))
                };
                preferred_frame_rate_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let preferred_subtitle_format_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                for value in [
                    subtitle::Type::Any,
                    subtitle::Type::Vtt,
                    subtitle::Type::Srt,
                    subtitle::Type::Ass,
                    subtitle::Type::Lrc,
                ] {
                    preferred_subtitle_format_popup
                        .addItemWithTitle(&NSString::from_str(&value.to_string()));
                }
                preferred_subtitle_format_popup.selectItemAtIndex(
                    match options.preferred_subtitle_format() {
                        subtitle::Type::Any => 0,
                        subtitle::Type::Vtt => 1,
                        subtitle::Type::Srt => 2,
                        subtitle::Type::Ass => 3,
                        subtitle::Type::Lrc => 4,
                    },
                );
                unsafe { preferred_subtitle_format_popup.setTarget(Some(target)) };
                unsafe {
                    preferred_subtitle_format_popup
                        .setAction(Some(sel!(preferredSubtitleFormatChanged:)))
                };
                preferred_subtitle_format_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let flatten_playlists_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Flatten Playlists")),
                        Some(target),
                        Some(sel!(flattenPlaylistsChanged:)),
                        self.mtm(),
                    )
                };
                flatten_playlists_checkbox.setState(if options.flatten_playlists() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let include_auto_generated_subtitles_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Include Auto-Generated Subtitles")),
                        Some(target),
                        Some(sel!(includeAutoGeneratedSubtitlesChanged:)),
                        self.mtm(),
                    )
                };
                include_auto_generated_subtitles_checkbox.setState(
                    if options.include_auto_generated_subtitles() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    },
                );
                let include_media_id_in_title_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Include Media ID in Title")),
                        Some(target),
                        Some(sel!(includeMediaIdInTitleChanged:)),
                        self.mtm(),
                    )
                };
                include_media_id_in_title_checkbox.setState(
                    if options.include_media_id_in_title() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    },
                );
                let include_super_resolutions_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Include Super Resolution Formats")),
                        Some(target),
                        Some(sel!(includeSuperResolutionsChanged:)),
                        self.mtm(),
                    )
                };
                include_super_resolutions_checkbox.setState(
                    if options.include_super_resolutions() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    },
                );
                let limit_characters_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Limit Filename Characters")),
                        Some(target),
                        Some(sel!(limitCharactersChanged:)),
                        self.mtm(),
                    )
                };
                limit_characters_checkbox.setState(if options.limit_characters() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let use_dearrow_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Use DeArrow")),
                        Some(target),
                        Some(sel!(useDearrowChanged:)),
                        self.mtm(),
                    )
                };
                use_dearrow_checkbox.setState(if options.use_dearrow() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let ytdlp_arguments_field = NSTextField::textFieldWithString(
                    &NSString::from_str(options.ytdlp_arguments()),
                    self.mtm(),
                );
                unsafe { ytdlp_arguments_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                ytdlp_arguments_field.setIdentifier(Some(ns_string!("discoveryArguments")));
                ytdlp_arguments_field
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                self.wrap_view(&[
                    SettingsDialogControllerRow::new(
                        &preferred_video_codec_popup,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Preferred Video Codec:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Show only video formats with this codec, or all of them when none match.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &preferred_audio_codec_popup,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Preferred Audio Codec:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Show only audio formats with this codec, or all of them when none match.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &preferred_frame_rate_popup,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Preferred Frame Rate:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Show only video formats with this frame rate, or all of them when none match.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &preferred_subtitle_format_popup,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Preferred Subtitle Format:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Save subtitles in this format. Any saves them as VTT.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &flatten_playlists_checkbox,
                        None,
                        Some(translation::_g(
                            "Load playlists faster by skipping each video's formats, subtitles and other details.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &include_auto_generated_subtitles_checkbox,
                        None,
                        Some(translation::_g(
                            "Offer automatically generated subtitles as well as uploaded ones.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &include_media_id_in_title_checkbox,
                        None,
                        Some(translation::_g(
                            "Add the media's ID to the end of its title.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &include_super_resolutions_checkbox,
                        None,
                        Some(translation::_g(
                            "Offer AI-upscaled video formats as well as original ones.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &limit_characters_checkbox,
                        None,
                        Some(translation::_g(
                            "Replace characters that Windows does not allow in filenames.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &use_dearrow_checkbox,
                        None,
                        Some(translation::_g(
                            "Replace YouTube titles with community-written ones.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &ytdlp_arguments_field,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("yt-dlp Arguments:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Extra arguments to pass to yt-dlp during discovery.",
                        )),
                    ),
                ])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn downloads_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::download_options() {
            Ok(options) => {
                let max_downloads_view = self.number_view(
                    ns_string!("maxDownloads"),
                    options.max_number_of_active_downloads(),
                    1..=10,
                    1,
                    250.0,
                );
                let overwrite_existing_files_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Overwrite Existing Files")),
                        Some(target),
                        Some(sel!(overwriteExistingFilesChanged:)),
                        self.mtm(),
                    )
                };
                overwrite_existing_files_checkbox.setState(if options.overwrite_existing_files() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let prevent_suspend_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Prevent Suspend")),
                        Some(target),
                        Some(sel!(preventSuspendChanged:)),
                        self.mtm(),
                    )
                };
                prevent_suspend_checkbox.setState(if options.prevent_suspend() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let ytdlp_arguments_field = NSTextField::textFieldWithString(
                    &NSString::from_str(options.ytdlp_arguments()),
                    self.mtm(),
                );
                unsafe { ytdlp_arguments_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                ytdlp_arguments_field.setIdentifier(Some(ns_string!("downloadArguments")));
                ytdlp_arguments_field
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                self.wrap_view(&[
                    SettingsDialogControllerRow::new(
                        &max_downloads_view,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g(
                                "Max Number of Running Downloads:",
                            )),
                            self.mtm(),
                        )),
                        None,
                    ),
                    SettingsDialogControllerRow::new(
                        &overwrite_existing_files_checkbox,
                        None,
                        None,
                    ),
                    SettingsDialogControllerRow::new(
                        &prevent_suspend_checkbox,
                        None,
                        Some(translation::_g(
                            "Keep your computer awake while downloads are running.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &ytdlp_arguments_field,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("yt-dlp Arguments:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Extra arguments to pass to yt-dlp while downloading.",
                        )),
                    ),
                ])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn extractor_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::extractor_options() {
            Ok(options) => {
                let cookies_browser_popup = NSPopUpButton::initWithFrame_pullsDown(
                    NSPopUpButton::alloc(self.mtm()),
                    NSRect::default(),
                    false,
                );
                for browser in [
                    cookies::Browser::None,
                    cookies::Browser::Brave,
                    cookies::Browser::Chrome,
                    cookies::Browser::Chromium,
                    cookies::Browser::Edge,
                    cookies::Browser::Firefox,
                    cookies::Browser::Opera,
                    cookies::Browser::Vivaldi,
                    cookies::Browser::Whale,
                ] {
                    cookies_browser_popup
                        .addItemWithTitle(&NSString::from_str(&browser.to_string()));
                }
                cookies_browser_popup.selectItemAtIndex(match options.cookies_browser() {
                    cookies::Browser::None => 0,
                    cookies::Browser::Brave => 1,
                    cookies::Browser::Chrome => 2,
                    cookies::Browser::Chromium => 3,
                    cookies::Browser::Edge => 4,
                    cookies::Browser::Firefox => 5,
                    cookies::Browser::Opera => 6,
                    cookies::Browser::Vivaldi => 7,
                    cookies::Browser::Whale => 8,
                });
                unsafe { cookies_browser_popup.setTarget(Some(target)) };
                unsafe { cookies_browser_popup.setAction(Some(sel!(cookiesBrowserChanged:))) };
                cookies_browser_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let cookies_path_control = self
                    .ivars()
                    .cookies_path_control
                    .get_or_init(|| NSPathControl::new(self.mtm()));
                cookies_path_control.setPathStyle(NSPathStyle::PopUp);
                cookies_path_control.setEditable(true);
                cookies_path_control
                    .setAllowedTypes(Some(&NSArray::from_slice(&[ns_string!("txt")])));
                cookies_path_control.setPlaceholderString(Some(&NSString::from_str(
                    &translation::_g("No file selected"),
                )));
                if options.cookies_path().is_file() {
                    cookies_path_control.setURL(Some(&NSURL::fileURLWithPath(
                        &NSString::from_str(&options.cookies_path().to_string_lossy()),
                    )));
                }
                cookies_path_control.setDelegate(Some(ProtocolObject::from_ref(self)));
                unsafe { cookies_path_control.setTarget(Some(target)) };
                unsafe { cookies_path_control.setAction(Some(sel!(cookiesFileChanged:))) };
                cookies_path_control
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let proxy_url_field = NSTextField::textFieldWithString(
                    &NSString::from_str(options.proxy_url()),
                    self.mtm(),
                );
                unsafe { proxy_url_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                proxy_url_field.setIdentifier(Some(ns_string!("proxyUrl")));
                proxy_url_field
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                let limit_download_speed_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Limit Download Speed")),
                        Some(target),
                        Some(sel!(limitDownloadSpeedChanged:)),
                        self.mtm(),
                    )
                };
                limit_download_speed_checkbox.setState(if options.speed_limit().is_some() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let speed_limit_view = self.ivars().speed_limit_view.get_or_init(|| {
                    self.number_view(
                        ns_string!("speedLimit"),
                        options.speed_limit().unwrap_or(1024),
                        512..=10240,
                        512,
                        90.0,
                    )
                });
                let speed_limit_row = NSStackView::stackViewWithViews(
                    &NSArray::from_slice(&[
                        &limit_download_speed_checkbox as &NSView,
                        speed_limit_view,
                        &NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("KiB/s")),
                            self.mtm(),
                        ),
                    ]),
                    self.mtm(),
                );
                for view in speed_limit_view.subviews() {
                    if let Ok(control) = view.downcast::<NSControl>() {
                        control.setEnabled(options.speed_limit().is_some());
                    }
                }
                let translate_metadata_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Translate Metadata and Chapters")),
                        Some(target),
                        Some(sel!(translateMetadataChanged:)),
                        self.mtm(),
                    )
                };
                translate_metadata_checkbox.setState(
                    if options.translate_metadata_and_chapters() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    },
                );
                let use_part_files_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Use Part Files")),
                        Some(target),
                        Some(sel!(usePartFilesChanged:)),
                        self.mtm(),
                    )
                };
                use_part_files_checkbox.setState(if options.use_part_files() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                let use_sponsorblock_checkbox = unsafe {
                    NSButton::checkboxWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Use SponsorBlock for YouTube")),
                        Some(target),
                        Some(sel!(useSponsorblockChanged:)),
                        self.mtm(),
                    )
                };
                use_sponsorblock_checkbox.setState(if options.use_sponsorblock() {
                    NSControlStateValueOn
                } else {
                    NSControlStateValueOff
                });
                self.wrap_view(&[
                    SettingsDialogControllerRow::new(
                        &cookies_browser_popup,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Cookies from Browser:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Use your sign-ins from this browser to reach private or age-restricted media.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        cookies_path_control,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Cookies File:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Use sign-ins from a cookies.txt file. Ignored when a browser is chosen.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &proxy_url_field,
                        Some(&NSTextField::labelWithString(
                            &NSString::from_str(&translation::_g("Proxy URL:")),
                            self.mtm(),
                        )),
                        Some(translation::_g(
                            "Connect to sites through this proxy server.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(&speed_limit_row, None, None),
                    SettingsDialogControllerRow::new(
                        &translate_metadata_checkbox,
                        None,
                        Some(translation::_g(
                            "Request YouTube titles and chapters in the app's language.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &use_part_files_checkbox,
                        None,
                        Some(translation::_g(
                            "Keep unfinished downloads in separate .part files.",
                        )),
                    ),
                    SettingsDialogControllerRow::new(
                        &use_sponsorblock_checkbox,
                        None,
                        Some(translation::_g(
                            "Cut sponsors, intros and other extras out of YouTube videos.",
                        )),
                    ),
                ])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn history_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::history_options() {
            Ok(options) => self.wrap_view(&[]),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn number_view(
        &self,
        identifier: &NSString,
        value: i32,
        range: RangeInclusive<i32>,
        increment: i32,
        width: f64,
    ) -> Retained<NSStackView> {
        let field =
            NSTextField::textFieldWithString(&NSString::from_str(&value.to_string()), self.mtm());
        unsafe { field.setDelegate(Some(ProtocolObject::from_ref(self))) };
        field.setIdentifier(Some(identifier));
        let stepper = NSStepper::new(self.mtm());
        stepper.setMinValue(f64::from(*range.start()));
        stepper.setMaxValue(f64::from(*range.end()));
        stepper.setIncrement(f64::from(increment));
        stepper.setValueWraps(false);
        stepper.setIntValue(value);
        stepper.setIdentifier(Some(identifier));
        unsafe { stepper.setTarget(Some(self)) };
        unsafe { stepper.setAction(Some(sel!(numberStepperChanged:))) };
        let view = NSStackView::stackViewWithViews(
            &NSArray::from_slice(&[&field as &NSView, &stepper as &NSView]),
            self.mtm(),
        );
        view.widthAnchor()
            .constraintEqualToConstant(width)
            .setActive(true);
        view
    }

    fn postprocessing_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::postprocessing_options() {
            Ok(options) => self.wrap_view(&[]),
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn save_number(&self, identifier: &NSString, value: i32) {
        let result = if identifier == ns_string!("maxConnections") {
            config::aria2_options().and_then(|mut options| {
                options.set_max_connections_per_server(value);
                config::set_aria2_options(options)
            })
        } else if identifier == ns_string!("maxDownloads") {
            config::download_options().and_then(|mut options| {
                options.set_max_number_of_active_downloads(value);
                config::set_download_options(options)
            })
        } else if identifier == ns_string!("minSplitSize") {
            config::aria2_options().and_then(|mut options| {
                options.set_min_split_size(value);
                config::set_aria2_options(options)
            })
        } else {
            config::extractor_options().and_then(|mut options| {
                options.set_speed_limit(Some(value));
                config::set_extractor_options(options)
            })
        };
        if let Err(error) = result {
            error::show_error_alert(error.to_string(), self.mtm());
        }
    }

    fn translation_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::translation_options() {
            Ok(options) => {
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
                language_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                self.wrap_view(&[SettingsDialogControllerRow::new(
                    &language_popup,
                    Some(&NSTextField::labelWithString(
                        &NSString::from_str(&translation::_g("Language:")),
                        self.mtm(),
                    )),
                    Some(translation::_g("Restart the app to use the new language.")),
                )])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn updates_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::update_options() {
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
                self.wrap_view(&[
                    SettingsDialogControllerRow::new(
                        &automatically_check_for_updates_checkbox,
                        None,
                        None,
                    ),
                    SettingsDialogControllerRow::new(&allow_preview_updates_checkbox, None, None),
                ])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn window_tab_view_controller(&self) -> Retained<NSViewController> {
        let target: &AnyObject = self;
        match config::window_options() {
            Ok(options) => {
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
                theme_popup
                    .widthAnchor()
                    .constraintEqualToConstant(250.0)
                    .setActive(true);
                self.wrap_view(&[SettingsDialogControllerRow::new(
                    &theme_popup,
                    Some(&NSTextField::labelWithString(
                        &NSString::from_str(&translation::_g("Theme:")),
                        self.mtm(),
                    )),
                    None,
                )])
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
                self.wrap_view(&[])
            }
        }
    }

    fn wrap_view(&self, rows: &[SettingsDialogControllerRow]) -> Retained<NSViewController> {
        let view = if rows.is_empty() {
            NSView::new(self.mtm())
        } else {
            let mut grid_rows = Vec::new();
            let mut padded_rows = Vec::new();
            for row in rows {
                if !grid_rows.is_empty() {
                    padded_rows.push(grid_rows.len() as isize);
                }
                match row.label() {
                    Some(label) => {
                        grid_rows.push(NSArray::from_slice(&[label as &NSView, row.control()]))
                    }
                    None => grid_rows.push(NSArray::from_slice(&[
                        &*NSGridCell::emptyContentView(self.mtm()),
                        row.control(),
                    ])),
                }
                if let Some(subtitle) = row.subtitle() {
                    let indent = if row.label().is_none() { 22.0 } else { 0.0 };
                    let label = NSTextField::wrappingLabelWithString(
                        &NSString::from_str(subtitle),
                        self.mtm(),
                    );
                    label.setFont(Some(&NSFont::systemFontOfSize(
                        NSFont::smallSystemFontSize(),
                    )));
                    label.setPreferredMaxLayoutWidth(250.0 - indent);
                    label.setSelectable(false);
                    label.setTextColor(Some(&NSColor::secondaryLabelColor()));
                    label.setTranslatesAutoresizingMaskIntoConstraints(false);
                    let subtitle_view = NSView::new(self.mtm());
                    subtitle_view.addSubview(&label);
                    label
                        .bottomAnchor()
                        .constraintEqualToAnchor(&subtitle_view.bottomAnchor())
                        .setActive(true);
                    label
                        .leadingAnchor()
                        .constraintEqualToAnchor_constant(&subtitle_view.leadingAnchor(), indent)
                        .setActive(true);
                    label
                        .topAnchor()
                        .constraintEqualToAnchor(&subtitle_view.topAnchor())
                        .setActive(true);
                    label
                        .trailingAnchor()
                        .constraintEqualToAnchor(&subtitle_view.trailingAnchor())
                        .setActive(true);
                    label
                        .widthAnchor()
                        .constraintEqualToConstant(250.0 - indent)
                        .setActive(true);
                    grid_rows.push(NSArray::from_slice(&[
                        &*NSGridCell::emptyContentView(self.mtm()),
                        &*subtitle_view,
                    ]));
                }
            }
            let grid_view = NSGridView::gridViewWithViews(
                &NSArray::from_retained_slice(&grid_rows),
                self.mtm(),
            );
            grid_view
                .columnAtIndex(0)
                .setXPlacement(NSGridCellPlacement::Trailing);
            grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
            grid_view.setRowSpacing(4.0);
            for index in padded_rows {
                grid_view.rowAtIndex(index).setTopPadding(6.0);
            }
            Retained::into_super(grid_view)
        };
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

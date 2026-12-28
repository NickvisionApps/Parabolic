use crate::controls::error::ErrorAlert;
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class,
    msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSBackingStoreType, NSButton, NSColor, NSControlSize, NSFont, NSFontAttributeName,
    NSFontDescriptorSymbolicTraits, NSFontWeightRegular, NSForegroundColorAttributeName, NSImage,
    NSImageSymbolConfiguration, NSImageView, NSLinkAttributeName, NSMutableParagraphStyle,
    NSParagraphStyleAttributeName, NSStrikethroughStyleAttributeName, NSTextAlignment, NSTextField,
    NSTextTab, NSTextView, NSTitlebarSeparatorStyle, NSToolbar, NSToolbarDelegate,
    NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem,
    NSToolbarSpaceItemIdentifier, NSView, NSViewController, NSWindow, NSWindowController,
    NSWindowDelegate, NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringMarkdownInterpretedSyntax,
    NSAttributedStringMarkdownParsingFailurePolicy, NSAttributedStringMarkdownParsingOptions,
    NSDictionary, NSInlinePresentationIntent, NSInlinePresentationIntentAttributeName,
    NSMutableAttributedString, NSNumber, NSObjectProtocol, NSPoint, NSPresentationIntent,
    NSPresentationIntentAttributeName, NSPresentationIntentKind, NSRange, NSRect, NSSize, NSString,
    ns_string,
};
use parabolic_core::{app, translation};
use std::{cell::Cell, thread};

#[derive(Debug, Default)]
pub struct Ivars {
    checking_for_updates: Cell<bool>,
}

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct MainWindowController;

    unsafe impl NSObjectProtocol for MainWindowController {}

    unsafe impl NSToolbarDelegate for MainWindowController {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("addDownload"),
                unsafe { NSToolbarFlexibleSpaceItemIdentifier },
                unsafe { NSToolbarSpaceItemIdentifier },
            ])
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[ns_string!("addDownload")])
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            if identifier == ns_string!("addDownload") {
                let item = NSToolbarItem::initWithItemIdentifier(
                    NSToolbarItem::alloc(self.mtm()),
                    identifier,
                );
                item.setLabel(&NSString::from_str(&translation::_g("Add")));
                item.setToolTip(Some(&NSString::from_str(&translation::_g("Add Download"))));
                item.setPaletteLabel(&NSString::from_str(&translation::_g("Add Download")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("plus"),
                        Some(&NSString::from_str(&translation::_g("Add Download"))),
                    )
                    .as_deref(),
                );
                item.setBordered(true);
                let target: &AnyObject = self;
                unsafe { item.setTarget(Some(target)) }
                unsafe { item.setAction(Some(sel!(addDownload:))) }
                Some(item)
            } else {
                None
            }
        }
    }

    unsafe impl NSWindowDelegate for MainWindowController {}

    impl MainWindowController {
        #[unsafe(method(addDownload:))]
        fn add_download(&self, _sender: Option<&AnyObject>) {
            //TODO
        }
    }
);

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    struct WhatsNewViewController;

    unsafe impl NSObjectProtocol for WhatsNewViewController {}

    impl WhatsNewViewController {
        #[unsafe(method(ok:))]
        fn ok(&self, _sender: &NSButton) {
            unsafe { self.dismissController(None) };
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            let parsing_options = NSAttributedStringMarkdownParsingOptions::new();
            parsing_options.setInterpretedSyntax(NSAttributedStringMarkdownInterpretedSyntax::Full);
            parsing_options.setFailurePolicy(
                NSAttributedStringMarkdownParsingFailurePolicy::ReturnPartiallyParsedIfPossible,
            );
            let markdown = NSAttributedString::initWithMarkdownString_options_baseURL_error(
                NSAttributedString::alloc(),
                &NSString::from_str(app::CHANGELOG),
                Some(&parsing_options),
                None,
            )
            .unwrap_or_else(|_| {
                NSAttributedString::initWithString(
                    NSAttributedString::alloc(),
                    &NSString::from_str(app::CHANGELOG),
                )
            });
            let changelog = NSMutableAttributedString::new();
            let mut block = None;
            let mut index = 0;
            let mut list_item = None;
            let mut paragraph_style = NSMutableParagraphStyle::new();
            while index < markdown.length() {
                let mut range = NSRange::new(0, 0);
                let attributes =
                    unsafe { markdown.attributesAtIndex_effectiveRange(index, &mut range) };
                index = range.end();
                let intent = attributes
                    .objectForKey(unsafe { NSPresentationIntentAttributeName })
                    .and_then(|value| value.downcast::<NSPresentationIntent>().ok());
                let mut code_block = false;
                let mut header_level = 0;
                let mut item = None;
                let mut list_depth = 0;
                let mut ordered = false;
                let mut quote = false;
                let mut parent = intent.clone();
                while let Some(current) = parent {
                    match current.intentKind() {
                        NSPresentationIntentKind::BlockQuote => quote = true,
                        NSPresentationIntentKind::CodeBlock => code_block = true,
                        NSPresentationIntentKind::Header => header_level = current.headerLevel(),
                        NSPresentationIntentKind::ListItem => {
                            if item.is_none() {
                                item = Some(current.clone());
                            }
                        }
                        NSPresentationIntentKind::OrderedList => {
                            ordered |= list_depth == 0;
                            list_depth += 1;
                        }
                        NSPresentationIntentKind::UnorderedList => list_depth += 1,
                        _ => {}
                    }
                    parent = current.parentIntent();
                }
                let size = match header_level {
                    0 => NSFont::systemFontSize(),
                    1 => 20.0,
                    2 => 17.0,
                    _ => 15.0,
                };
                let color = if quote {
                    NSColor::secondaryLabelColor()
                } else {
                    NSColor::labelColor()
                };
                let identity = intent.map(|intent| intent.identity());
                if identity != block {
                    block = identity;
                    if changelog.length() > 0 {
                        changelog.mutableString().appendString(ns_string!("\n"));
                    }
                    let indent = 20.0 * (list_depth + usize::from(quote)) as f64;
                    paragraph_style = NSMutableParagraphStyle::new();
                    paragraph_style.setFirstLineHeadIndent(indent);
                    paragraph_style.setHeadIndent(indent);
                    paragraph_style.setParagraphSpacing(8.0);
                    if let Some(item) = item
                        && list_item != Some(item.identity())
                    {
                        list_item = Some(item.identity());
                        paragraph_style.setFirstLineHeadIndent(indent - 20.0);
                        paragraph_style.setTabStops(Some(&NSArray::from_retained_slice(&[
                            unsafe {
                                NSTextTab::initWithTextAlignment_location_options(
                                    NSTextTab::alloc(),
                                    NSTextAlignment::Left,
                                    indent,
                                    &NSDictionary::new(),
                                )
                            },
                        ])));
                        let marker = if ordered {
                            format!("{}.\t", item.ordinal())
                        } else {
                            "•\t".to_owned()
                        };
                        changelog.appendAttributedString(&*unsafe {
                            NSAttributedString::initWithString_attributes(
                                NSAttributedString::alloc(),
                                &NSString::from_str(&marker),
                                Some(&NSDictionary::from_slices(
                                    &[
                                        NSFontAttributeName,
                                        NSForegroundColorAttributeName,
                                        NSParagraphStyleAttributeName,
                                    ],
                                    &[
                                        &*NSFont::systemFontOfSize(size) as &AnyObject,
                                        &color,
                                        &paragraph_style,
                                    ],
                                )),
                            )
                        });
                    }
                }
                let inline = NSInlinePresentationIntent(
                    attributes
                        .objectForKey(unsafe { NSInlinePresentationIntentAttributeName })
                        .and_then(|value| value.downcast::<NSNumber>().ok())
                        .map_or(0, |value| value.unsignedIntegerValue()),
                );
                let mut font = if code_block || inline.contains(NSInlinePresentationIntent::Code) {
                    NSFont::monospacedSystemFontOfSize_weight(size, unsafe { NSFontWeightRegular })
                } else {
                    NSFont::systemFontOfSize(size)
                };
                let mut traits = font.fontDescriptor().symbolicTraits();
                if header_level > 0
                    || inline.contains(NSInlinePresentationIntent::StronglyEmphasized)
                {
                    traits |= NSFontDescriptorSymbolicTraits::TraitBold;
                }
                if inline.contains(NSInlinePresentationIntent::Emphasized) {
                    traits |= NSFontDescriptorSymbolicTraits::TraitItalic;
                }
                if let Some(styled_font) = NSFont::fontWithDescriptor_size(
                    &font
                        .fontDescriptor()
                        .fontDescriptorWithSymbolicTraits(traits),
                    size,
                ) {
                    font = styled_font;
                }
                let run = markdown
                    .attributedSubstringFromRange(range)
                    .string()
                    .to_string();
                let text = NSMutableAttributedString::initWithString(
                    NSMutableAttributedString::alloc(),
                    &NSString::from_str(if code_block {
                        run.strip_suffix('\n').unwrap_or(&run)
                    } else {
                        &run
                    }),
                );
                let text_range = NSRange::new(0, text.length());
                unsafe { text.addAttribute_value_range(NSFontAttributeName, &font, text_range) };
                unsafe {
                    text.addAttribute_value_range(
                        NSForegroundColorAttributeName,
                        &color,
                        text_range,
                    )
                };
                unsafe {
                    text.addAttribute_value_range(
                        NSParagraphStyleAttributeName,
                        &paragraph_style,
                        text_range,
                    )
                };
                if inline.contains(NSInlinePresentationIntent::Strikethrough) {
                    unsafe {
                        text.addAttribute_value_range(
                            NSStrikethroughStyleAttributeName,
                            &NSNumber::new_isize(1),
                            text_range,
                        )
                    };
                }
                if let Some(link) = attributes.objectForKey(unsafe { NSLinkAttributeName }) {
                    unsafe {
                        text.addAttribute_value_range(NSLinkAttributeName, &link, text_range)
                    };
                }
                changelog.appendAttributedString(&text);
            }
            let icon = NSImageView::imageViewWithImage(
                &NSImage::imageWithSystemSymbolName_accessibilityDescription(
                    ns_string!("sparkles"),
                    None,
                )
                .unwrap_or_default(),
                self.mtm(),
            );
            icon.setContentTintColor(Some(&NSColor::systemBlueColor()));
            icon.setSymbolConfiguration(Some(
                &NSImageSymbolConfiguration::configurationWithPointSize_weight(48.0, unsafe {
                    NSFontWeightRegular
                }),
            ));
            let heading = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g("What's New?")),
                self.mtm(),
            );
            heading.setFont(Some(&NSFont::boldSystemFontOfSize(22.0)));
            let version = NSTextField::labelWithString(
                &NSString::from_str(&translation::_f("Version {0}", &[&*app::VERSION])),
                self.mtm(),
            );
            version.setTextColor(Some(&NSColor::secondaryLabelColor()));
            let scroll_view = NSTextView::scrollableTextView(self.mtm());
            scroll_view.setDrawsBackground(false);
            if let Some(text_view) = scroll_view
                .documentView()
                .and_then(|view| view.downcast::<NSTextView>().ok())
            {
                text_view.setDrawsBackground(false);
                text_view.setEditable(false);
                text_view.setTextContainerInset(NSSize::new(16.0, 0.0));
                if let Some(text_container) = unsafe { text_view.textContainer() } {
                    text_container.setLineFragmentPadding(0.0);
                }
                if let Some(text_storage) = unsafe { text_view.textStorage() } {
                    text_storage.setAttributedString(&changelog);
                }
            }
            let ok_button = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(&translation::_g("OK")),
                    Some(target),
                    Some(sel!(ok:)),
                    self.mtm(),
                )
            };
            ok_button.setControlSize(NSControlSize::ExtraLarge);
            ok_button.setKeyEquivalent(ns_string!("\r"));
            let view = NSView::new(self.mtm());
            for subview in [
                &*icon as &NSView,
                &heading,
                &version,
                &scroll_view,
                &ok_button,
            ] {
                subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(subview);
            }
            for constraint in [
                view.widthAnchor().constraintEqualToConstant(500.0),
                view.heightAnchor().constraintEqualToConstant(560.0),
                icon.topAnchor()
                    .constraintEqualToAnchor_constant(&view.topAnchor(), 48.0),
                icon.leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
                heading
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&icon.bottomAnchor(), 40.0),
                heading
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 60.0),
                version
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&heading.bottomAnchor(), 4.0),
                version
                    .leadingAnchor()
                    .constraintEqualToAnchor(&heading.leadingAnchor()),
                scroll_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&version.bottomAnchor(), 20.0),
                scroll_view
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 44.0),
                scroll_view
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -44.0),
                scroll_view
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&ok_button.topAnchor(), -16.0),
                ok_button.widthAnchor().constraintEqualToConstant(128.0),
                ok_button
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                ok_button
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
            ] {
                constraint.setActive(true);
            }
            self.setView(&view);
        }
    }
);

impl MainWindowController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(10.0, 10.0), NSSize::new(900.0, 700.0)),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
                    | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(&translation::_p(
            "AppName",
            "Parabolic",
        )));
        window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
            String::new()
        } else {
            translation::_g("Preview")
        }));
        window.setTitlebarAppearsTransparent(true);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::Automatic);
        window.setToolbarStyle(NSWindowToolbarStyle::Unified);
        let content_view_controller = NSViewController::new(mtm);
        content_view_controller.setView(&NSView::initWithFrame(
            NSView::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 700.0)),
        ));
        window.setContentViewController(Some(&content_view_controller));
        window.setContentMinSize(NSSize::new(800.0, 600.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        this.setWindowFrameAutosaveName(ns_string!("MainWindow"));
        window.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("MainToolbar"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
        toolbar.setAllowsUserCustomization(true);
        toolbar.setAutosavesConfiguration(true);
        window.setToolbar(Some(&toolbar));
        this
    }

    pub fn check_for_updates(&self) {
        if self.ivars().checking_for_updates.get() {
            return;
        }
        self.ivars().checking_for_updates.set(true);
        if let Some(window) = self.window() {
            window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
                translation::_g("Checking for updates...")
            } else {
                translation::_f(
                    "Preview | {0}",
                    &[&translation::_g("Checking for updates...")],
                )
            }));
        }
        let this = MainThreadBound::new(self.retain(), self.mtm());
        thread::spawn(move || {
            let update = app::check_for_updates();
            DispatchQueue::main().exec_async(move || {
                if let Some(mtm) = MainThreadMarker::new() {
                    let this = this.get(mtm);
                    this.ivars().checking_for_updates.set(false);
                    if let Some(window) = this.window() {
                        window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
                            String::new()
                        } else {
                            translation::_g("Preview")
                        }));
                    }
                    match update {
                        Ok(_) => {
                            //TODO
                        }
                        Err(error) => ErrorAlert::new(error.to_string(), mtm).run(),
                    }
                }
            });
        });
    }

    pub fn show_whats_new(&self) {
        if let Some(window) = self.window()
            && window.attachedSheet().is_none()
            && let Some(controller) = window.contentViewController()
        {
            controller.presentViewControllerAsSheet(&WhatsNewViewController::new(self.mtm()));
        }
    }
}

impl WhatsNewViewController {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

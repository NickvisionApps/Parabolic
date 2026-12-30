use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class,
    msg_send,
    rc::Retained,
    runtime::{AnyObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSButton, NSColor, NSControlSize, NSFont, NSFontAttributeName, NSFontDescriptorSymbolicTraits,
    NSFontWeightRegular, NSForegroundColorAttributeName, NSImage, NSImageSymbolConfiguration,
    NSImageView, NSLinkAttributeName, NSModalResponseCancel, NSModalResponseOK,
    NSMutableParagraphStyle, NSParagraphStyleAttributeName, NSPasteboard, NSPasteboardTypeString,
    NSStrikethroughStyleAttributeName, NSTextAlignment, NSTextField, NSTextTab, NSTextView, NSView,
    NSViewController,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringMarkdownInterpretedSyntax,
    NSAttributedStringMarkdownParsingFailurePolicy, NSAttributedStringMarkdownParsingOptions,
    NSDictionary, NSInlinePresentationIntent, NSInlinePresentationIntentAttributeName,
    NSMutableAttributedString, NSNumber, NSObjectProtocol, NSPresentationIntent,
    NSPresentationIntentAttributeName, NSPresentationIntentKind, NSRange, NSSize, NSString,
    ns_string,
};
use parabolic_core::translation;
use std::cell::OnceCell;

#[derive(Debug)]
pub struct Ivars {
    action: OnceCell<(Retained<AnyObject>, Sel)>,
    button: String,
    cancellable: bool,
    copyable: bool,
    heading: String,
    markdown: String,
    subtitle: Option<String>,
    symbol: &'static NSString,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct MarkdownViewController;

    unsafe impl NSObjectProtocol for MarkdownViewController {}

    impl MarkdownViewController {
        #[unsafe(method(cancel:))]
        fn cancel(&self, _sender: &NSButton) {
            if let Some(sheet) = self.view().window()
                && let Some(parent) = sheet.sheetParent()
            {
                parent.endSheet_returnCode(&sheet, NSModalResponseCancel);
            }
        }

        #[unsafe(method(copyText:))]
        fn copy_text(&self, _sender: &NSButton) {
            let pasteboard = NSPasteboard::generalPasteboard();
            pasteboard.clearContents();
            pasteboard.setString_forType(&NSString::from_str(&self.ivars().markdown), unsafe {
                NSPasteboardTypeString
            });
        }

        #[unsafe(method(done:))]
        fn done(&self, _sender: &NSButton) {
            if let Some(sheet) = self.view().window()
                && let Some(parent) = sheet.sheetParent()
            {
                parent.endSheet_returnCode(&sheet, NSModalResponseOK);
            }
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
                &NSString::from_str(&self.ivars().markdown),
                Some(&parsing_options),
                None,
            )
            .unwrap_or_else(|_| {
                NSAttributedString::initWithString(
                    NSAttributedString::alloc(),
                    &NSString::from_str(&self.ivars().markdown),
                )
            });
            let document = NSMutableAttributedString::new();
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
                    if document.length() > 0 {
                        document.mutableString().appendString(ns_string!("\n"));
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
                        document.appendAttributedString(&*unsafe {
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
                document.appendAttributedString(&text);
            }
            let icon = NSImageView::imageViewWithImage(
                &NSImage::imageWithSystemSymbolName_accessibilityDescription(
                    self.ivars().symbol,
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
                &NSString::from_str(&self.ivars().heading),
                self.mtm(),
            );
            heading.setFont(Some(&NSFont::boldSystemFontOfSize(22.0)));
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
                    text_storage.setAttributedString(&document);
                }
            }
            let done_button = unsafe {
                NSButton::buttonWithTitle_target_action(
                    &NSString::from_str(&self.ivars().button),
                    Some(target),
                    Some(sel!(done:)),
                    self.mtm(),
                )
            };
            if let Some((target, action)) = self.ivars().action.get() {
                unsafe { done_button.setTarget(Some(target)) };
                unsafe { done_button.setAction(Some(*action)) };
            }
            done_button.setControlSize(NSControlSize::ExtraLarge);
            done_button.setKeyEquivalent(ns_string!("\r"));
            let view = NSView::new(self.mtm());
            for subview in [&*icon as &NSView, &heading, &scroll_view, &done_button] {
                subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(subview);
            }
            for constraint in [
                view.widthAnchor().constraintEqualToConstant(560.0),
                view.heightAnchor().constraintEqualToConstant(600.0),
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
                scroll_view
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 44.0),
                scroll_view
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -44.0),
                scroll_view
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&done_button.topAnchor(), -16.0),
                done_button.widthAnchor().constraintEqualToConstant(128.0),
                done_button
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                done_button
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
            ] {
                constraint.setActive(true);
            }
            if let Some(text) = &self.ivars().subtitle {
                let subtitle =
                    NSTextField::wrappingLabelWithString(&NSString::from_str(text), self.mtm());
                subtitle.setTextColor(Some(&NSColor::secondaryLabelColor()));
                subtitle.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&subtitle);
                for constraint in [
                    subtitle
                        .topAnchor()
                        .constraintEqualToAnchor_constant(&heading.bottomAnchor(), 4.0),
                    subtitle
                        .leadingAnchor()
                        .constraintEqualToAnchor(&heading.leadingAnchor()),
                    subtitle
                        .trailingAnchor()
                        .constraintEqualToAnchor_constant(&view.trailingAnchor(), -60.0),
                    scroll_view
                        .topAnchor()
                        .constraintEqualToAnchor_constant(&subtitle.bottomAnchor(), 20.0),
                ] {
                    constraint.setActive(true);
                }
            } else {
                scroll_view
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&heading.bottomAnchor(), 20.0)
                    .setActive(true);
            }
            if self.ivars().cancellable {
                let cancel_button = unsafe {
                    NSButton::buttonWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Cancel")),
                        Some(target),
                        Some(sel!(cancel:)),
                        self.mtm(),
                    )
                };
                cancel_button.setControlSize(NSControlSize::ExtraLarge);
                cancel_button.setKeyEquivalent(ns_string!("\u{1b}"));
                cancel_button.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&cancel_button);
                for constraint in [
                    cancel_button.widthAnchor().constraintEqualToConstant(128.0),
                    cancel_button
                        .trailingAnchor()
                        .constraintEqualToAnchor_constant(&done_button.leadingAnchor(), -12.0),
                    cancel_button
                        .bottomAnchor()
                        .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
                ] {
                    constraint.setActive(true);
                }
            }
            if self.ivars().copyable {
                let copy_button = unsafe {
                    NSButton::buttonWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Copy")),
                        Some(target),
                        Some(sel!(copyText:)),
                        self.mtm(),
                    )
                };
                copy_button.setControlSize(NSControlSize::ExtraLarge);
                copy_button.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&copy_button);
                for constraint in [
                    copy_button.widthAnchor().constraintEqualToConstant(128.0),
                    copy_button
                        .leadingAnchor()
                        .constraintEqualToAnchor_constant(&view.leadingAnchor(), 20.0),
                    copy_button
                        .bottomAnchor()
                        .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
                ] {
                    constraint.setActive(true);
                }
            }
            self.setView(&view);
        }
    }
);

impl MarkdownViewController {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        symbol: &'static NSString,
        heading: impl Into<String>,
        subtitle: Option<String>,
        markdown: impl Into<String>,
        button: impl Into<String>,
        cancellable: bool,
        copyable: bool,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            action: OnceCell::new(),
            button: button.into(),
            cancellable,
            copyable,
            heading: heading.into(),
            markdown: markdown.into(),
            subtitle,
            symbol,
        });
        unsafe { msg_send![super(this), init] }
    }

    pub fn set_action(&self, target: &AnyObject, action: Sel) {
        let _ = self.ivars().action.set((target.retain(), action));
    }
}

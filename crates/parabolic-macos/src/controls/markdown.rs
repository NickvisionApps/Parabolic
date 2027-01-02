use crate::helpers::traits::NSControlExt;
use num_traits::ToPrimitive;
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
use std::{cell::OnceCell, collections::HashSet};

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
            let options = NSAttributedStringMarkdownParsingOptions::new();
            options.setInterpretedSyntax(NSAttributedStringMarkdownInterpretedSyntax::Full);
            options.setFailurePolicy(
                NSAttributedStringMarkdownParsingFailurePolicy::ReturnPartiallyParsedIfPossible,
            );
            let markdown = NSAttributedString::initWithMarkdownString_options_baseURL_error(
                NSAttributedString::alloc(),
                &NSString::from_str(&self.ivars().markdown),
                Some(&options),
                None,
            )
            .unwrap_or_else(|_| {
                NSAttributedString::initWithString(
                    NSAttributedString::alloc(),
                    &NSString::from_str(&self.ivars().markdown),
                )
            });
            let document = NSMutableAttributedString::new();
            let mut identity = None;
            let mut index = 0;
            let mut marked_items = HashSet::new();
            let mut paragraph_style = NSMutableParagraphStyle::new();
            while index < markdown.length() {
                let mut range = NSRange::new(0, 0);
                let attributes =
                    unsafe { markdown.attributesAtIndex_effectiveRange(index, &raw mut range) };
                index = range.end();
                let intent = attributes
                    .objectForKey(unsafe { NSPresentationIntentAttributeName })
                    .and_then(|value| value.downcast::<NSPresentationIntent>().ok());
                let mut block = MarkdownViewControllerBlock::default();
                block.read_intent(intent.as_deref());
                let block_identity = intent.map(|intent| intent.identity());
                if block_identity != identity {
                    identity = block_identity;
                    if document.length() > 0 {
                        document.mutableString().appendString(ns_string!("\n"));
                    }
                    paragraph_style = NSMutableParagraphStyle::new();
                    paragraph_style.setFirstLineHeadIndent(block.indent());
                    paragraph_style.setHeadIndent(block.indent());
                    paragraph_style.setParagraphSpacing(8.0);
                    if let Some(item) = block.item()
                        && marked_items.insert(item.identity())
                    {
                        block.append_marker(&document, item, &paragraph_style);
                    }
                }
                let run = markdown
                    .attributedSubstringFromRange(range)
                    .string()
                    .to_string();
                block.append_run(&document, &run, &attributes, &paragraph_style);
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
                    Some(self),
                    Some(sel!(done:)),
                    self.mtm(),
                )
            };
            if let Some(&(ref target, action)) = self.ivars().action.get() {
                done_button.set_target_action(target, action);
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
            if let Some(ref text) = self.ivars().subtitle {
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
                        Some(self),
                        Some(sel!(cancel:)),
                        self.mtm(),
                    )
                };
                cancel_button.setControlSize(NSControlSize::ExtraLarge);
                cancel_button.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&cancel_button);
                cancel_button
                    .widthAnchor()
                    .constraintEqualToConstant(128.0)
                    .setActive(true);
                cancel_button
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0)
                    .setActive(true);
                cancel_button.setKeyEquivalent(ns_string!("\u{1b}"));
                cancel_button
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&done_button.leadingAnchor(), -12.0)
                    .setActive(true);
            }
            if self.ivars().copyable {
                let copy_button = unsafe {
                    NSButton::buttonWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Copy")),
                        Some(self),
                        Some(sel!(copyText:)),
                        self.mtm(),
                    )
                };
                copy_button.setControlSize(NSControlSize::ExtraLarge);
                copy_button.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&copy_button);
                copy_button
                    .widthAnchor()
                    .constraintEqualToConstant(128.0)
                    .setActive(true);
                copy_button
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0)
                    .setActive(true);
                copy_button
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 20.0)
                    .setActive(true);
            }
            self.setView(&view);
        }
    }
);

#[derive(Debug, Default)]
struct MarkdownViewControllerBlock {
    code_block: bool,
    header_level: isize,
    item: Option<Retained<NSPresentationIntent>>,
    list_depth: usize,
    ordered: bool,
    quote: bool,
}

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
        self.ivars().action.set((target.retain(), action)).ok();
    }
}

impl MarkdownViewControllerBlock {
    pub fn item(&self) -> Option<&NSPresentationIntent> {
        self.item.as_deref()
    }

    fn append_marker(
        &self,
        document: &NSMutableAttributedString,
        item: &NSPresentationIntent,
        paragraph_style: &NSMutableParagraphStyle,
    ) {
        let indent = self.indent();
        paragraph_style.setFirstLineHeadIndent(indent - 20.0);
        paragraph_style.setTabStops(Some(&NSArray::from_retained_slice(&[unsafe {
            NSTextTab::initWithTextAlignment_location_options(
                NSTextTab::alloc(),
                NSTextAlignment::Left,
                indent,
                &NSDictionary::new(),
            )
        }])));
        document.appendAttributedString(&*unsafe {
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &NSString::from_str(&self.marker(item)),
                Some(&NSDictionary::from_slices(
                    &[
                        NSFontAttributeName,
                        NSForegroundColorAttributeName,
                        NSParagraphStyleAttributeName,
                    ],
                    &[
                        &*NSFont::systemFontOfSize(self.size()) as &AnyObject,
                        &self.color(),
                        paragraph_style,
                    ],
                )),
            )
        });
    }

    fn append_run(
        &self,
        document: &NSMutableAttributedString,
        run: &str,
        attributes: &NSDictionary<NSString, AnyObject>,
        paragraph_style: &NSMutableParagraphStyle,
    ) {
        let inline = NSInlinePresentationIntent(
            attributes
                .objectForKey(unsafe { NSInlinePresentationIntentAttributeName })
                .and_then(|value| value.downcast::<NSNumber>().ok())
                .map_or(0, |value| value.unsignedIntegerValue()),
        );
        let text = NSMutableAttributedString::initWithString(
            NSMutableAttributedString::alloc(),
            &NSString::from_str(if self.code_block {
                run.strip_suffix('\n').unwrap_or(run)
            } else {
                run
            }),
        );
        let text_range = NSRange::new(0, text.length());
        unsafe {
            text.addAttribute_value_range(NSFontAttributeName, &self.font(inline), text_range);
        };
        unsafe {
            text.addAttribute_value_range(
                NSForegroundColorAttributeName,
                &self.color(),
                text_range,
            );
        };
        unsafe {
            text.addAttribute_value_range(
                NSParagraphStyleAttributeName,
                paragraph_style,
                text_range,
            );
        };
        if inline.contains(NSInlinePresentationIntent::Strikethrough) {
            unsafe {
                text.addAttribute_value_range(
                    NSStrikethroughStyleAttributeName,
                    &NSNumber::new_isize(1),
                    text_range,
                );
            };
        }
        if let Some(link) = attributes.objectForKey(unsafe { NSLinkAttributeName }) {
            unsafe { text.addAttribute_value_range(NSLinkAttributeName, &link, text_range) };
        }
        document.appendAttributedString(&text);
    }

    fn color(&self) -> Retained<NSColor> {
        if self.quote {
            NSColor::secondaryLabelColor()
        } else {
            NSColor::labelColor()
        }
    }

    fn font(&self, inline: NSInlinePresentationIntent) -> Retained<NSFont> {
        let size = self.size();
        let font = if self.code_block || inline.contains(NSInlinePresentationIntent::Code) {
            NSFont::monospacedSystemFontOfSize_weight(size, unsafe { NSFontWeightRegular })
        } else {
            NSFont::systemFontOfSize(size)
        };
        let mut traits = font.fontDescriptor().symbolicTraits();
        if self.header_level > 0 || inline.contains(NSInlinePresentationIntent::StronglyEmphasized)
        {
            traits |= NSFontDescriptorSymbolicTraits::TraitBold;
        }
        if inline.contains(NSInlinePresentationIntent::Emphasized) {
            traits |= NSFontDescriptorSymbolicTraits::TraitItalic;
        }
        NSFont::fontWithDescriptor_size(
            &font
                .fontDescriptor()
                .fontDescriptorWithSymbolicTraits(traits),
            size,
        )
        .unwrap_or(font)
    }

    fn indent(&self) -> f64 {
        20.0 * (self.list_depth + usize::from(self.quote))
            .to_f64()
            .unwrap_or_default()
    }

    fn marker(&self, item: &NSPresentationIntent) -> String {
        if self.ordered {
            format!("{}.\t", item.ordinal())
        } else {
            "\u{2022}\t".to_owned()
        }
    }

    fn read_intent(&mut self, intent: Option<&NSPresentationIntent>) {
        let mut parent = intent.map(Message::retain);
        while let Some(current) = parent {
            match current.intentKind() {
                NSPresentationIntentKind::BlockQuote => self.quote = true,
                NSPresentationIntentKind::CodeBlock => self.code_block = true,
                NSPresentationIntentKind::Header => self.header_level = current.headerLevel(),
                NSPresentationIntentKind::ListItem => {
                    if self.item.is_none() {
                        self.item = Some(current.clone());
                    }
                }
                NSPresentationIntentKind::OrderedList => {
                    self.ordered |= self.list_depth == 0;
                    self.list_depth += 1;
                }
                NSPresentationIntentKind::UnorderedList => self.list_depth += 1,
                _ => {}
            }
            parent = current.parentIntent();
        }
    }

    fn size(&self) -> f64 {
        match self.header_level {
            0 => NSFont::systemFontSize(),
            1 => 20.0,
            2 => 17.0,
            _ => 15.0,
        }
    }
}

use crate::helpers::traits::{NSControlExt, NSImageExt};
use objc2::{
    ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSBezelStyle, NSButton, NSCellImagePosition, NSCollectionView, NSCollectionViewDataSource,
    NSCollectionViewDelegate, NSCollectionViewFlowLayout, NSCollectionViewItem, NSColor, NSImage,
    NSImageView, NSIndexPathNSCollectionViewAdditions, NSPopover, NSPopoverBehavior, NSScrollView,
    NSSearchField, NSView, NSViewController,
};
use objc2_foundation::{
    NSArray, NSDictionary, NSIndexPath, NSInteger, NSObjectProtocol, NSPoint, NSRect, NSRectEdge,
    NSSet, NSSize, NSString, NSURL, ns_string,
};
use parabolic_core::translation;
use std::cell::{OnceCell, RefCell};

#[derive(Debug, Default)]
pub struct Ivars {
    collection_view: OnceCell<Retained<NSCollectionView>>,
    default_icon: String,
    icon: RefCell<String>,
    popover: OnceCell<Retained<NSPopover>>,
    search_field: OnceCell<Retained<NSSearchField>>,
    symbols: OnceCell<Vec<(String, String)>>,
    visible: RefCell<Vec<String>>,
}

define_class!(
    #[unsafe(super = NSButton)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct IconPicker;

    unsafe impl NSObjectProtocol for IconPicker {}

    unsafe impl NSCollectionViewDataSource for IconPicker {
        #[unsafe(method(collectionView:numberOfItemsInSection:))]
        fn number_of_items(
            &self,
            _collection_view: &NSCollectionView,
            _section: NSInteger,
        ) -> NSInteger {
            self.ivars().visible.borrow().len() as NSInteger
        }

        #[unsafe(method_id(collectionView:itemForRepresentedObjectAtIndexPath:))]
        fn item_for_represented_object(
            &self,
            collection_view: &NSCollectionView,
            index_path: &NSIndexPath,
        ) -> Retained<NSCollectionViewItem> {
            let item =
                collection_view.makeItemWithIdentifier_forIndexPath(ns_string!("icon"), index_path);
            if let Some(name) = self
                .ivars()
                .visible
                .borrow()
                .get(index_path.item() as usize)
                && let Some(image_view) = item.imageView()
            {
                image_view.setImage(Some(&NSImage::symbol_or(
                    name,
                    &self.ivars().default_icon,
                    name,
                )));
                image_view.setToolTip(Some(&NSString::from_str(name)));
            }
            item
        }
    }

    unsafe impl NSCollectionViewDelegate for IconPicker {
        #[unsafe(method(collectionView:didSelectItemsAtIndexPaths:))]
        fn on_did_select_items(
            &self,
            _collection_view: &NSCollectionView,
            index_paths: &NSSet<NSIndexPath>,
        ) {
            let name = index_paths.anyObject().and_then(|index_path| {
                self.ivars()
                    .visible
                    .borrow()
                    .get(index_path.item() as usize)
                    .cloned()
            });
            if let Some(name) = name {
                self.set_icon_name(&name);
                unsafe { self.tryToPerform_with(sel!(iconSelected:), Some(self)) };
                if let Some(popover) = self.ivars().popover.get() {
                    popover.close();
                }
            }
        }
    }

    impl IconPicker {
        #[unsafe(method(searchChanged:))]
        fn on_search_changed(&self, _sender: &NSSearchField) {
            self.filter();
        }

        #[unsafe(method(showIcons:))]
        fn show_icons(&self, _sender: &NSButton) {
            let popover = self.ivars().popover.get_or_init(|| {
                let target: &AnyObject = self;
                let search_field = NSSearchField::new(self.mtm());
                search_field.setPlaceholderString(Some(&NSString::from_str(&translation::_g(
                    "Search icons…",
                ))));
                search_field.setSendsSearchStringImmediately(true);
                search_field.set_target_action(target, sel!(searchChanged:));
                let layout = NSCollectionViewFlowLayout::new(self.mtm());
                layout.setItemSize(NSSize::new(32.0, 32.0));
                layout.setMinimumInteritemSpacing(4.0);
                layout.setMinimumLineSpacing(4.0);
                let collection_view = NSCollectionView::new(self.mtm());
                collection_view.setCollectionViewLayout(Some(&layout));
                collection_view.setSelectable(true);
                unsafe {
                    collection_view.registerClass_forItemWithIdentifier(
                        Some(IconPickerItem::class()),
                        ns_string!("icon"),
                    )
                };
                collection_view.setDataSource(Some(ProtocolObject::from_ref(self)));
                collection_view.setDelegate(Some(ProtocolObject::from_ref(self)));
                let scroll_view = NSScrollView::new(self.mtm());
                scroll_view.setHasVerticalScroller(true);
                scroll_view.setDocumentView(Some(&collection_view));
                scroll_view.setDrawsBackground(false);
                collection_view.setBackgroundColors(Some(&NSArray::from_retained_slice(&[
                    NSColor::clearColor(),
                ])));
                let view = NSView::initWithFrame(
                    NSView::alloc(self.mtm()),
                    NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(280.0, 320.0)),
                );
                for subview in [&*search_field as &NSView, &scroll_view] {
                    subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                    view.addSubview(subview);
                }
                for constraint in [
                    search_field
                        .topAnchor()
                        .constraintEqualToAnchor_constant(&view.topAnchor(), 10.0),
                    search_field
                        .leadingAnchor()
                        .constraintEqualToAnchor_constant(&view.leadingAnchor(), 10.0),
                    search_field
                        .trailingAnchor()
                        .constraintEqualToAnchor_constant(&view.trailingAnchor(), -10.0),
                    scroll_view
                        .topAnchor()
                        .constraintEqualToAnchor_constant(&search_field.bottomAnchor(), 8.0),
                    scroll_view
                        .leadingAnchor()
                        .constraintEqualToAnchor(&search_field.leadingAnchor()),
                    scroll_view
                        .trailingAnchor()
                        .constraintEqualToAnchor(&search_field.trailingAnchor()),
                    scroll_view
                        .bottomAnchor()
                        .constraintEqualToAnchor_constant(&view.bottomAnchor(), -10.0),
                ] {
                    constraint.setActive(true);
                }
                let view_controller = NSViewController::new(self.mtm());
                view_controller.setView(&view);
                let popover = NSPopover::new(self.mtm());
                popover.setBehavior(NSPopoverBehavior::Transient);
                popover.setContentViewController(Some(&view_controller));
                self.ivars().collection_view.get_or_init(|| collection_view);
                self.ivars().search_field.get_or_init(|| search_field);
                popover
            });
            if let Some(search_field) = self.ivars().search_field.get() {
                search_field.setStringValue(ns_string!(""));
            }
            self.filter();
            popover.showRelativeToRect_ofView_preferredEdge(self.bounds(), self, NSRectEdge::MaxY);
        }
    }
);

define_class!(
    #[unsafe(super = NSCollectionViewItem)]
    #[thread_kind = MainThreadOnly]
    #[ivars = ()]
    #[derive(Debug)]
    struct IconPickerItem;

    unsafe impl NSObjectProtocol for IconPickerItem {}

    impl IconPickerItem {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let image_view = NSImageView::new(self.mtm());
            self.setView(&image_view);
            self.setImageView(Some(&image_view));
        }
    }
);

impl IconPicker {
    pub fn new(default_icon: impl Into<String>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            default_icon: default_icon.into(),
            ..Ivars::default()
        });
        let this: Retained<Self> =
            unsafe { msg_send![super(this), initWithFrame: NSRect::default()] };
        this.setBezelStyle(NSBezelStyle::Push);
        this.setTitle(ns_string!(""));
        this.setImagePosition(NSCellImagePosition::ImageOnly);
        this.setToolTip(Some(&NSString::from_str(&translation::_g("Choose Icon"))));
        this.set_target_action(&this, sel!(showIcons:));
        this.widthAnchor()
            .constraintEqualToConstant(60.0)
            .setActive(true);
        this.set_icon_name("");
        this
    }

    fn filter(&self) {
        let symbols = self.ivars().symbols.get_or_init(|| {
            let mut symbols = Vec::new();
            let search = unsafe {
                NSDictionary::<NSString, AnyObject>::dictionaryWithContentsOfURL_error(
                    &NSURL::fileURLWithPath(ns_string!(
                        "/System/Library/CoreServices/CoreGlyphs.bundle/Contents/Resources/symbol_search.plist"
                    )),
                )
            }
            .ok();
            if let Some(availability) = unsafe {
                NSDictionary::<NSString, AnyObject>::dictionaryWithContentsOfURL_error(
                    &NSURL::fileURLWithPath(ns_string!(
                        "/System/Library/CoreServices/CoreGlyphs.bundle/Contents/Resources/name_availability.plist"
                    )),
                )
            }
            .ok()
            .and_then(|plist| plist.objectForKey(ns_string!("symbols")))
            .and_then(|names| names.downcast::<NSDictionary>().ok())
            {
                for name in availability.allKeys() {
                    if let Ok(name) = name.downcast::<NSString>() {
                        let mut keywords = name.to_string();
                        if let Some(words) = search
                            .as_ref()
                            .and_then(|search| search.objectForKey(&name))
                            .and_then(|words| words.downcast::<NSArray>().ok())
                        {
                            for word in words {
                                if let Ok(word) = word.downcast::<NSString>() {
                                    keywords += " ";
                                    keywords += &word.to_string();
                                }
                            }
                        }
                        symbols.push((name.to_string(), keywords.to_lowercase()));
                    }
                }
            }
            symbols.sort();
            symbols
        });
        if let Some(search_field) = self.ivars().search_field.get() {
            let search = search_field.stringValue().to_string().to_lowercase();
            *self.ivars().visible.borrow_mut() = symbols
                .iter()
                .filter(|(_, keywords)| keywords.contains(&search))
                .map(|(name, _)| name.clone())
                .collect();
        }
        if let Some(collection_view) = self.ivars().collection_view.get() {
            collection_view.reloadData();
        }
    }

    pub fn icon_name(&self) -> String {
        self.ivars().icon.borrow().clone()
    }

    pub fn set_icon_name(&self, value: &str) {
        let value = if value.is_empty() {
            &self.ivars().default_icon
        } else {
            value
        };
        *self.ivars().icon.borrow_mut() = value.to_owned();
        self.setImage(Some(&NSImage::symbol_or(
            value,
            &self.ivars().default_icon,
            &translation::_g("Icon"),
        )));
    }
}

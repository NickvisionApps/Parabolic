use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::Retained,
    runtime::{AnyObject, Sel},
};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSButton,
    NSControl, NSControlStateValueOff, NSControlStateValueOn, NSImage, NSMenu, NSMenuItem,
    NSPopUpButton,
};
use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle, NSRect, NSString};
use parabolic_core::window::Theme;
use std::{
    fmt::Display,
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use strum::VariantArray;

pub trait DispatchQueueExt {
    fn run_blocking<T: Send + 'static>(
        work: impl FnOnce() -> T + Send + 'static,
        completion: impl FnOnce(T, MainThreadMarker) + 'static,
        mtm: MainThreadMarker,
    );
}

pub trait NSApplicationExt {
    fn set_theme(&self, theme: Theme);
}

pub trait NSButtonExt {
    fn checkbox(
        title: &str,
        checked: bool,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<NSButton>;
}

pub trait NSControlExt {
    fn set_target_action(&self, target: &AnyObject, action: Sel);
}

pub trait NSDateFormatterExt {
    fn date_text(time: SystemTime) -> Retained<NSString>;
}

pub trait NSImageExt {
    fn symbol_or(name: &str, fallback: &str, description: &str) -> Retained<NSImage>;
}

pub trait NSMenuExt {
    fn add_submenu(&self, title: &NSString, mtm: MainThreadMarker) -> Retained<NSMenu>;
}

pub trait NSPopUpButtonExt {
    fn with_variant<T: Display + PartialEq + VariantArray>(
        selected: T,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<NSPopUpButton>;

    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T>;
}

impl DispatchQueueExt for DispatchQueue {
    fn run_blocking<T: Send + 'static>(
        work: impl FnOnce() -> T + Send + 'static,
        completion: impl FnOnce(T, MainThreadMarker) + 'static,
        mtm: MainThreadMarker,
    ) {
        let completion = MainThreadBound::new(completion, mtm);
        thread::spawn(move || {
            let result = work();
            Self::main().exec_async(move || {
                if let Some(mtm) = MainThreadMarker::new() {
                    completion.into_inner(mtm)(result, mtm);
                }
            });
        });
    }
}

impl NSApplicationExt for NSApplication {
    fn set_theme(&self, theme: Theme) {
        match theme {
            Theme::Dark => self.setAppearance(
                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }).as_deref(),
            ),
            Theme::Light => self.setAppearance(
                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref(),
            ),
            Theme::System => self.setAppearance(None),
        }
    }
}

impl NSButtonExt for NSButton {
    fn checkbox(
        title: &str,
        checked: bool,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = unsafe {
            Self::checkboxWithTitle_target_action(
                &NSString::from_str(title),
                Some(target),
                Some(action),
                mtm,
            )
        };
        this.setState(if checked {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        this
    }
}

impl NSControlExt for NSControl {
    fn set_target_action(&self, target: &AnyObject, action: Sel) {
        unsafe { self.setTarget(Some(target)) };
        unsafe { self.setAction(Some(action)) };
    }
}

impl NSDateFormatterExt for NSDateFormatter {
    fn date_text(time: SystemTime) -> Retained<NSString> {
        Self::localizedStringFromDate_dateStyle_timeStyle(
            &NSDate::dateWithTimeIntervalSince1970(
                time.duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs_f64(),
            ),
            NSDateFormatterStyle::LongStyle,
            NSDateFormatterStyle::NoStyle,
        )
    }
}

impl NSImageExt for NSImage {
    fn symbol_or(name: &str, fallback: &str, description: &str) -> Retained<Self> {
        let description = NSString::from_str(description);
        Self::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str(name),
            Some(&description),
        )
        .or_else(|| {
            Self::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(fallback),
                Some(&description),
            )
        })
        .unwrap_or_default()
    }
}

impl NSMenuExt for NSMenu {
    fn add_submenu(&self, title: &NSString, mtm: MainThreadMarker) -> Retained<Self> {
        let item = NSMenuItem::new(mtm);
        let menu = Self::initWithTitle(Self::alloc(mtm), title);
        item.setTitle(title);
        item.setSubmenu(Some(&menu));
        self.addItem(&item);
        menu
    }
}

impl NSPopUpButtonExt for NSPopUpButton {
    fn with_variant<T: Display + PartialEq + VariantArray>(
        selected: T,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::initWithFrame_pullsDown(Self::alloc(mtm), NSRect::default(), false);
        for value in T::VARIANTS {
            this.addItemWithTitle(&NSString::from_str(&value.to_string()));
        }
        this.selectItemAtIndex(
            T::VARIANTS
                .iter()
                .position(|value| *value == selected)
                .and_then(|index| isize::try_from(index).ok())
                .unwrap_or_default(),
        );
        this.set_target_action(target, action);
        this.widthAnchor()
            .constraintEqualToConstant(250.0)
            .setActive(true);
        this
    }

    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T> {
        T::VARIANTS
            .get(usize::try_from(self.indexOfSelectedItem()).ok()?)
            .copied()
    }
}

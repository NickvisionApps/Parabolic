use objc2::{
    MainThreadMarker, MainThreadOnly,
    rc::Retained,
    runtime::{AnyObject, Sel},
};
use objc2_app_kit::{
    NSButton, NSControl, NSControlStateValueOff, NSControlStateValueOn, NSMenu, NSMenuItem,
    NSPopUpButton,
};
use objc2_foundation::{NSRect, NSString};
use std::fmt::Display;
use strum::VariantArray;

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

impl NSButtonExt for NSButton {
    fn checkbox(
        title: &str,
        checked: bool,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<NSButton> {
        let this = unsafe {
            NSButton::checkboxWithTitle_target_action(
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

impl NSMenuExt for NSMenu {
    fn add_submenu(&self, title: &NSString, mtm: MainThreadMarker) -> Retained<NSMenu> {
        let item = NSMenuItem::new(mtm);
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), title);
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
    ) -> Retained<NSPopUpButton> {
        let this = NSPopUpButton::initWithFrame_pullsDown(
            NSPopUpButton::alloc(mtm),
            NSRect::default(),
            false,
        );
        for value in T::VARIANTS {
            this.addItemWithTitle(&NSString::from_str(&value.to_string()));
        }
        this.selectItemAtIndex(
            T::VARIANTS
                .iter()
                .position(|value| *value == selected)
                .unwrap_or_default() as isize,
        );
        this.set_target_action(target, action);
        this.widthAnchor()
            .constraintEqualToConstant(250.0)
            .setActive(true);
        this
    }

    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T> {
        T::VARIANTS
            .get(self.indexOfSelectedItem() as usize)
            .copied()
    }
}

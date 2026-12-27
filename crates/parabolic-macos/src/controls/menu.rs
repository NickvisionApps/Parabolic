use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::{NSString, ns_string};
use parabolic_core::translation;

pub fn set_main_menu(app: &NSApplication, mtm: MainThreadMarker) {
    let main_menu = NSMenu::new(mtm);
    let app_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_p("AppName", "Parabolic")),
        mtm,
    );
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_p("AppName", "About Parabolic")),
            Some(sel!(orderFrontStandardAboutPanel:)),
            ns_string!(""),
        )
    };
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Settings…")),
            Some(sel!(openSettings:)),
            ns_string!(","),
        )
    };
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    let services_menu = add_submenu(
        &app_menu,
        &NSString::from_str(&translation::_g("Services")),
        mtm,
    );
    app.setServicesMenu(Some(&services_menu));
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_p("AppName", "Hide Parabolic")),
            Some(sel!(hide:)),
            ns_string!("h"),
        )
    };
    unsafe {
        app_menu
            .addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(&translation::_g("Hide Others")),
                Some(sel!(hideOtherApplications:)),
                ns_string!("h"),
            )
            .setKeyEquivalentModifierMask(
                NSEventModifierFlags::Command | NSEventModifierFlags::Option,
            );
    };
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Show All")),
            Some(sel!(unhideAllApplications:)),
            ns_string!(""),
        )
    };
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        app_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_p("AppName", "Quit Parabolic")),
            Some(sel!(terminate:)),
            ns_string!("q"),
        )
    };
    let file_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_g("File")),
        mtm,
    );
    unsafe {
        file_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Close Window")),
            Some(sel!(performClose:)),
            ns_string!("w"),
        )
    };
    let edit_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_g("Edit")),
        mtm,
    );
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Undo")),
            Some(sel!(undo:)),
            ns_string!("z"),
        )
    };
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Redo")),
            Some(sel!(redo:)),
            ns_string!("Z"),
        )
    };
    edit_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Cut")),
            Some(sel!(cut:)),
            ns_string!("x"),
        )
    };
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Copy")),
            Some(sel!(copy:)),
            ns_string!("c"),
        )
    };
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Paste")),
            Some(sel!(paste:)),
            ns_string!("v"),
        )
    };
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Paste and Match Style")),
            Some(sel!(pasteAsPlainText:)),
            ns_string!("V"),
        )
    };
    unsafe {
        edit_menu
            .addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(&translation::_g("Delete")),
                Some(sel!(delete:)),
                ns_string!(""),
            )
            .setKeyEquivalentModifierMask(
                NSEventModifierFlags::Command
                    | NSEventModifierFlags::Option
                    | NSEventModifierFlags::Shift,
            );
    };
    unsafe {
        edit_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Select All")),
            Some(sel!(selectAll:)),
            ns_string!("a"),
        )
    };
    let view_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_g("View")),
        mtm,
    );
    unsafe {
        view_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Show Toolbar")),
            Some(sel!(toggleToolbarShown:)),
            ns_string!(""),
        )
    };
    unsafe {
        view_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Customize Toolbar…")),
            Some(sel!(runToolbarCustomizationPalette:)),
            ns_string!(""),
        )
    };
    view_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        view_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Show Sidebar")),
            Some(sel!(toggleSidebar:)),
            ns_string!(""),
        )
    };
    unsafe {
        view_menu
            .addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(&translation::_g("Enter Full Screen")),
                Some(sel!(toggleFullScreen:)),
                ns_string!("f"),
            )
            .setKeyEquivalentModifierMask(NSEventModifierFlags::Function);
    }
    let window_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_g("Window")),
        mtm,
    );
    unsafe {
        window_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Minimize")),
            Some(sel!(performMiniaturize:)),
            ns_string!("m"),
        )
    };
    unsafe {
        window_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Zoom")),
            Some(sel!(performZoom:)),
            ns_string!(""),
        )
    };
    window_menu.addItem(&NSMenuItem::separatorItem(mtm));
    unsafe {
        window_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&translation::_g("Bring All to Front")),
            Some(sel!(arrangeInFront:)),
            ns_string!(""),
        )
    };
    app.setWindowsMenu(Some(&window_menu));
    let help_menu = add_submenu(
        &main_menu,
        &NSString::from_str(&translation::_g("Help")),
        mtm,
    );
    app.setHelpMenu(Some(&help_menu));
    app.setMainMenu(Some(&main_menu));
}

fn add_submenu(parent: &NSMenu, title: &NSString, mtm: MainThreadMarker) -> Retained<NSMenu> {
    let item = NSMenuItem::new(mtm);
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), title);
    item.setTitle(title);
    item.setSubmenu(Some(&menu));
    parent.addItem(&item);
    menu
}

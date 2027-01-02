use crate::{controls::loading::LoadingViewController, helpers::traits::DispatchQueueExt};
use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    sel,
};
use objc2_app_kit::{
    NSAlert, NSAlertSecondButtonReturn, NSAlertStyle, NSBezelStyle, NSButton, NSButtonType,
    NSModalResponse, NSPasteboard, NSPasteboardTypeString, NSScrollView, NSStackView, NSTextField,
    NSTextView, NSUserInterfaceLayoutOrientation, NSView, NSWindow, NSWorkspace,
};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL, ns_string};
use parabolic_core::{debug, error::Report, translation};

#[derive(Debug)]
pub struct ErrorDetailsIvars {
    alert: Retained<NSAlert>,
    report: Report,
    scroll: Retained<NSScrollView>,
    stack: Retained<NSStackView>,
}

#[derive(Debug)]
pub struct ErrorAlert {
    details: Retained<ErrorDetails>,
}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = ErrorDetailsIvars]
    #[derive(Debug)]
    pub struct ErrorDetails;

    unsafe impl NSObjectProtocol for ErrorDetails {}

    impl ErrorDetails {
        #[unsafe(method(toggleDetails:))]
        fn toggle_details(&self, _sender: &NSButton) {
            let ivars = self.ivars();
            ivars.scroll.setHidden(!ivars.scroll.isHidden());
            ivars.stack.setFrameSize(ivars.stack.fittingSize());
            ivars.alert.layout();
        }
    }
);

impl ErrorDetails {
    pub fn report_bug(&self, window: Option<Retained<NSWindow>>) {
        let mtm = self.mtm();
        let loading = LoadingViewController::new(
            ns_string!("apple.terminal"),
            translation::_g("Loading Debugging Information"),
            translation::_g("Scanning your environment\u{2026}"),
            mtm,
            None,
        );
        let report = self.ivars().report.clone();
        let open = move |information: String, _mtm: MainThreadMarker| {
            let issue = report.issue(&information);
            if let Some(text) = issue.clipboard() {
                let pasteboard = NSPasteboard::generalPasteboard();
                pasteboard.clearContents();
                pasteboard.setString_forType(&NSString::from_str(text), unsafe {
                    NSPasteboardTypeString
                });
            }
            if let Some(url) = NSURL::URLWithString(&NSString::from_str(issue.url())) {
                NSWorkspace::sharedWorkspace().openURL(&url);
            }
        };
        if let Some(window) = window {
            loading.run_blocking(window, debug::report, open);
        } else {
            let panel = NSWindow::windowWithContentViewController(&loading);
            panel.makeKeyAndOrderFront(None);
            DispatchQueue::run_blocking(
                debug::report,
                move |information, mtm| {
                    panel.orderOut(None);
                    open(information, mtm);
                },
                mtm,
            );
        }
    }
}

impl ErrorAlert {
    pub fn new(report: impl Into<Report>, mtm: MainThreadMarker) -> Self {
        let report = report.into();
        let alert = NSAlert::new(mtm);
        alert.setAlertStyle(NSAlertStyle::Critical);
        alert.setMessageText(&NSString::from_str(&translation::_g("Error")));
        alert.setInformativeText(&NSString::from_str(&translation::_f(
            "{0} (Code: {1})",
            &[&report.description(), &report.code()],
        )));
        alert.addButtonWithTitle(&NSString::from_str(&translation::_g("OK")));
        if report.is_reportable() {
            alert.addButtonWithTitle(&NSString::from_str(&translation::_g("Report a Bug")));
        }
        let scroll = NSTextView::scrollableTextView(mtm);
        if let Some(text) = scroll
            .documentView()
            .and_then(|view| view.downcast::<NSTextView>().ok())
        {
            text.setString(&NSString::from_str(report.details()));
            text.setEditable(false);
        }
        scroll.setHidden(true);
        scroll
            .widthAnchor()
            .constraintEqualToConstant(260.0)
            .setActive(true);
        scroll
            .heightAnchor()
            .constraintEqualToConstant(120.0)
            .setActive(true);
        let stack = NSStackView::new(mtm);
        stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
        let details = ErrorDetails::alloc(mtm).set_ivars(ErrorDetailsIvars {
            alert: alert.clone(),
            report,
            scroll: scroll.clone(),
            stack: stack.clone(),
        });
        let details: Retained<ErrorDetails> = unsafe { msg_send![super(details), init] };
        let triangle = unsafe {
            NSButton::buttonWithTitle_target_action(
                ns_string!(""),
                Some(&details),
                Some(sel!(toggleDetails:)),
                mtm,
            )
        };
        triangle.setBezelStyle(NSBezelStyle::Disclosure);
        triangle.setButtonType(NSButtonType::PushOnPushOff);
        let label = NSTextField::labelWithString(
            &NSString::from_str(&translation::_g("View Details")),
            mtm,
        );
        let header = NSStackView::stackViewWithViews(
            &NSArray::from_slice(&[&*triangle as &NSView, &label]),
            mtm,
        );
        stack.addArrangedSubview(&header);
        stack.addArrangedSubview(&scroll);
        stack.setFrameSize(stack.fittingSize());
        alert.setAccessoryView(Some(&stack));
        Self { details }
    }

    pub fn run(&self, window: Option<&NSWindow>) {
        let alert = &self.details.ivars().alert;
        if let Some(window) = window {
            let details = self.details.clone();
            let parent = window.retain();
            alert.beginSheetModalForWindow_completionHandler(
                window,
                Some(&RcBlock::new(move |response: NSModalResponse| {
                    if response == NSAlertSecondButtonReturn {
                        details.report_bug(Some(parent.clone()));
                    }
                })),
            );
        } else if alert.runModal() == NSAlertSecondButtonReturn {
            self.details.report_bug(None);
        }
    }
}

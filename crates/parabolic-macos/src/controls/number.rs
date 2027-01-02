use crate::helpers::traits::NSControlExt;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::{Retained, Weak},
    runtime::{AnyObject, ProtocolObject, Sel},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSControlTextEditingDelegate, NSStackView, NSStepper, NSTextField,
    NSTextFieldDelegate, NSUserInterfaceLayoutOrientation, NSView,
};
use objc2_foundation::{NSNotification, NSObjectProtocol, NSString};
use std::ops::RangeInclusive;

#[derive(Debug)]
pub struct Ivars {
    action: Sel,
    field: Retained<NSTextField>,
    stepper: Retained<NSStepper>,
    target: Weak<AnyObject>,
}

define_class!(
    #[unsafe(super = NSStackView)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct NumberControl;

    unsafe impl NSObjectProtocol for NumberControl {}

    unsafe impl NSControlTextEditingDelegate for NumberControl {
        #[unsafe(method(controlTextDidChange:))]
        fn on_control_text_did_change(&self, _notification: &NSNotification) {
            if let Ok(value) = self.ivars().field.stringValue().to_string().parse::<i32>()
                && (self.ivars().stepper.minValue()..=self.ivars().stepper.maxValue())
                    .contains(&f64::from(value))
            {
                self.ivars().stepper.setIntValue(value);
                self.send_action();
            }
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn on_control_text_did_end_editing(&self, _notification: &NSNotification) {
            self.show_value();
        }
    }

    unsafe impl NSTextFieldDelegate for NumberControl {}

    impl NumberControl {
        #[unsafe(method(stepperChanged:))]
        fn on_stepper_changed(&self, _sender: &NSStepper) {
            self.show_value();
            self.send_action();
        }
    }
);

impl NumberControl {
    pub fn new(
        value: i32,
        range: RangeInclusive<i32>,
        increment: i32,
        width: f64,
        target: &AnyObject,
        action: Sel,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            action,
            field: NSTextField::textFieldWithString(&NSString::from_str(&value.to_string()), mtm),
            stepper: NSStepper::new(mtm),
            target: Weak::new(target),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        this.ivars().stepper.setMinValue(f64::from(*range.start()));
        this.ivars().stepper.setMaxValue(f64::from(*range.end()));
        this.ivars().stepper.setIncrement(f64::from(increment));
        this.ivars().stepper.setValueWraps(false);
        this.ivars().stepper.setIntValue(value);
        this.ivars()
            .stepper
            .set_target_action(&this, sel!(stepperChanged:));
        unsafe {
            this.ivars()
                .field
                .setDelegate(Some(ProtocolObject::from_ref(&*this)));
        };
        this.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
        this.setTranslatesAutoresizingMaskIntoConstraints(false);
        this.addArrangedSubview(&this.ivars().field as &NSView);
        this.addArrangedSubview(&this.ivars().stepper as &NSView);
        this.widthAnchor()
            .constraintEqualToConstant(width)
            .setActive(true);
        this
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.ivars().field.setEnabled(enabled);
        self.ivars().stepper.setEnabled(enabled);
    }

    pub fn value(&self) -> i32 {
        self.ivars().stepper.intValue()
    }

    fn send_action(&self) {
        unsafe {
            NSApplication::sharedApplication(self.mtm()).sendAction_to_from(
                self.ivars().action,
                self.ivars().target.load().as_deref(),
                Some(self),
            )
        };
    }

    fn show_value(&self) {
        self.ivars()
            .field
            .setStringValue(&NSString::from_str(&self.value().to_string()));
    }
}

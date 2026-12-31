use adw::{glib, prelude::*};
use std::{
    fmt::Display,
    time::{SystemTime, UNIX_EPOCH},
};
use strum::VariantArray;

pub trait PrbButtonExt {
    fn with_flat_icon(icon_name: &str, tooltip: &str) -> Self;
}

pub trait PrbComboRowExt {
    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T>;
    fn set_variants<T: Display + PartialEq + VariantArray>(&self, selected: T);
    fn unellipsize(&self);
}

pub trait PrbDateTimeExt {
    fn date_text(time: SystemTime) -> String;
}

pub trait PrbEntryRowExt {
    fn mark_required(&self);
}

pub trait PrbImageExt {
    fn set_icon_name_or(&self, icon_name: &str, fallback: &str);
}

impl PrbButtonExt for gtk::Button {
    fn with_flat_icon(icon_name: &str, tooltip: &str) -> Self {
        let this = gtk::Button::from_icon_name(icon_name);
        this.set_tooltip_text(Some(tooltip));
        this.set_valign(gtk::Align::Center);
        this.add_css_class("flat");
        this
    }
}

impl PrbComboRowExt for adw::ComboRow {
    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T> {
        T::VARIANTS.get(self.selected() as usize).copied()
    }

    fn set_variants<T: Display + PartialEq + VariantArray>(&self, selected: T) {
        let model = gtk::StringList::new(&[]);
        for variant in T::VARIANTS {
            model.append(&variant.to_string());
        }
        self.set_model(Some(&model));
        self.set_selected(
            T::VARIANTS
                .iter()
                .position(|variant| *variant == selected)
                .unwrap_or_default() as u32,
        );
    }

    fn unellipsize(&self) {
        if let Some(factory) = self.factory().and_downcast::<gtk::SignalListItemFactory>() {
            factory.connect_setup(|_, item| {
                if let Some(label) = item
                    .downcast_ref::<gtk::ListItem>()
                    .and_then(|item| item.child())
                    .and_then(|child| child.first_child())
                    .and_downcast::<gtk::Label>()
                {
                    label.set_ellipsize(gtk::pango::EllipsizeMode::None);
                }
            });
        }
    }
}

impl PrbDateTimeExt for glib::DateTime {
    fn date_text(time: SystemTime) -> String {
        glib::DateTime::from_unix_local(
            time.duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or_default(),
        )
        .and_then(|time| time.format("%x"))
        .map(|text| text.to_string())
        .unwrap_or_default()
    }
}

impl PrbEntryRowExt for adw::EntryRow {
    fn mark_required(&self) {
        if let Some(text) = self.delegate().and_downcast::<gtk::Text>() {
            text.update_property(&[gtk::accessible::Property::Required(true)]);
        }
    }
}

impl PrbImageExt for gtk::Image {
    fn set_icon_name_or(&self, icon_name: &str, fallback: &str) {
        self.set_icon_name(Some(
            if gtk::IconTheme::for_display(&self.display()).has_icon(icon_name) {
                icon_name
            } else {
                fallback
            },
        ));
    }
}

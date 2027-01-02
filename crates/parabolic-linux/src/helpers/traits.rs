use adw::{
    glib::{self, clone},
    prelude::*,
};
use gtk::{accessible, pango};
use parabolic_core::{translation, window::Theme};
use std::{
    fmt::Display,
    time::{SystemTime, UNIX_EPOCH},
};
use strum::VariantArray;

pub trait PrbButtonExt {
    fn with_cancel(dialog: &impl IsA<adw::Dialog>) -> Self;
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

pub trait PrbStyleManagerExt {
    fn set_theme(&self, theme: Theme);
}

impl PrbButtonExt for gtk::Button {
    fn with_cancel(dialog: &impl IsA<adw::Dialog>) -> Self {
        let dialog = dialog.upcast_ref::<adw::Dialog>().clone();
        let this = Self::with_label(&translation::_g("Cancel"));
        this.connect_clicked(clone!(
            #[weak]
            dialog,
            move |_| {
                dialog.close();
            }
        ));
        this
    }

    fn with_flat_icon(icon_name: &str, tooltip: &str) -> Self {
        let this = Self::from_icon_name(icon_name);
        this.set_tooltip_text(Some(tooltip));
        this.set_valign(gtk::Align::Center);
        this.add_css_class("flat");
        this
    }
}

impl PrbComboRowExt for adw::ComboRow {
    fn selected_variant<T: Copy + VariantArray>(&self) -> Option<T> {
        usize::try_from(self.selected())
            .ok()
            .and_then(|index| T::VARIANTS.get(index))
            .copied()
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
                .and_then(|index| u32::try_from(index).ok())
                .unwrap_or_default(),
        );
    }

    fn unellipsize(&self) {
        if let Some(factory) = self.factory().and_downcast::<gtk::SignalListItemFactory>() {
            factory.connect_setup(|_, item| {
                if let Some(label) = item
                    .downcast_ref::<gtk::ListItem>()
                    .and_then(ListItemExt::child)
                    .and_then(|child| child.first_child())
                    .and_downcast::<gtk::Label>()
                {
                    label.set_ellipsize(pango::EllipsizeMode::None);
                }
            });
        }
    }
}

impl PrbDateTimeExt for glib::DateTime {
    fn date_text(time: SystemTime) -> String {
        Self::from_unix_local(
            time.duration_since(UNIX_EPOCH)
                .map_or_default(|duration| i64::try_from(duration.as_secs()).unwrap_or_default()),
        )
        .and_then(|time| time.format("%x"))
        .map_or_default(|text| text.to_string())
    }
}

impl PrbEntryRowExt for adw::EntryRow {
    fn mark_required(&self) {
        if let Some(text) = self.delegate().and_downcast::<gtk::Text>() {
            text.update_property(&[accessible::Property::Required(true)]);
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

impl PrbStyleManagerExt for adw::StyleManager {
    fn set_theme(&self, theme: Theme) {
        self.set_color_scheme(match theme {
            Theme::Dark => adw::ColorScheme::ForceDark,
            Theme::Light => adw::ColorScheme::ForceLight,
            Theme::System => adw::ColorScheme::Default,
        });
    }
}

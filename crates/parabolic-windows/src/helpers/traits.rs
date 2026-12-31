use std::{
    fmt::Display,
    time::{SystemTime, UNIX_EPOCH},
};
use strum::VariantArray;
use windows::{Globalization::DateTimeFormatting::DateTimeFormatter, core::HSTRING};
use windows_reactor::{ComboBox, DateTime, FontIcon};

pub trait ComboBoxExt {
    fn selected_variant<T: Copy + VariantArray>(index: Option<usize>) -> Option<T>;

    fn variants<T: Display + PartialEq + VariantArray>(self, selected: T) -> Self;
}

pub trait DateTimeFormatterExt {
    fn date_text(time: SystemTime) -> String;
}

pub trait FontIconExt {
    fn code_or(self, code: &str, fallback: &str) -> Self;
}

impl ComboBoxExt for ComboBox {
    fn selected_variant<T: Copy + VariantArray>(index: Option<usize>) -> Option<T> {
        index.and_then(|index| T::VARIANTS.get(index)).copied()
    }

    fn variants<T: Display + PartialEq + VariantArray>(self, selected: T) -> Self {
        self.items_source(T::VARIANTS.iter().map(ToString::to_string))
            .selected_index(T::VARIANTS.iter().position(|value| *value == selected))
    }
}

impl DateTimeFormatterExt for DateTimeFormatter {
    fn date_text(time: SystemTime) -> String {
        DateTimeFormatter::CreateDateTimeFormatter(&HSTRING::from("shortdate"))
            .and_then(|formatter| {
                formatter.Format(DateTime {
                    universal_time: (time
                        .duration_since(UNIX_EPOCH)
                        .map(|duration| duration.as_secs() as i64)
                        .unwrap_or_default()
                        + 11_644_473_600)
                        * 10_000_000,
                })
            })
            .map(|text| text.to_string_lossy())
            .unwrap_or_default()
    }
}

impl FontIconExt for FontIcon {
    fn code_or(self, code: &str, fallback: &str) -> Self {
        self.glyph(
            [code, fallback]
                .into_iter()
                .find_map(|code| u32::from_str_radix(code, 16).ok().and_then(char::from_u32))
                .unwrap_or_default()
                .to_string(),
        )
    }
}

use std::fmt::Display;
use strum::VariantArray;
use windows_reactor::ComboBox;

pub trait ComboBoxExt {
    fn selected_variant<T: Copy + VariantArray>(index: Option<usize>) -> Option<T>;

    fn variants<T: Display + PartialEq + VariantArray>(self, selected: T) -> Self;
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

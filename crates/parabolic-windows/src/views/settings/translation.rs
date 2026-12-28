use crate::controls::{
    error::ErrorDialog,
    settings::{ContentAlignment, SettingsCard, SettingsLayout},
};
use parabolic_core::{config, translation};
use std::iter;
use windows::{Globalization::Language, core::HSTRING};
use windows_reactor::{
    ComboBox, Component, ComponentContext, ContentDialogExt, HorizontalAlignment, View, ViewContext,
};

#[derive(Debug)]
pub enum TranslationViewMessage {
    DialogClosed,
    LanguageSelected(Option<usize>),
}

#[derive(Debug)]
pub struct TranslationView {
    error: Option<String>,
}

impl Component for TranslationView {
    type Input = ContentAlignment;
    type Message = TranslationViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::translation_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            TranslationViewMessage::DialogClosed => self.error = None,
            TranslationViewMessage::LanguageSelected(index) => {
                if let Some(index) = index {
                    self.error = config::translation_options()
                        .and_then(|mut options| {
                            options.set_language(
                                index
                                    .checked_sub(1)
                                    .and_then(|index| translation::available_languages().get(index))
                                    .map_or(translation::FOLLOW_SYSTEM_LANGUAGE, String::as_str),
                            );
                            config::set_translation_options(options)
                        })
                        .err()
                        .map(|error| error.to_string());
                }
            }
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Translation"))
                .cards([View::from(
                    SettingsCard::new()
                        .header(translation::_g("Language"))
                        .description(translation::_g("Restart the app to use the new language."))
                        .content_alignment(*alignment)
                        .content(
                            ComboBox::new()
                                .width(200.0)
                                .horizontal_alignment(HorizontalAlignment::Left)
                                .automation_name(translation::_g("Language"))
                                .items_source(iter::once(translation::_g("System")).chain(
                                    translation::available_languages().iter().map(|language| {
                                        Language::CreateLanguage(&HSTRING::from(
                                            language.replace('_', "-"),
                                        ))
                                        .and_then(|value| value.NativeName())
                                        .map_or_else(
                                            |_| language.clone(),
                                            |name| name.to_string_lossy(),
                                        )
                                    }),
                                ))
                                .selected_index(
                                    config::translation_options()
                                        .ok()
                                        .and_then(|options| {
                                            translation::available_languages()
                                                .iter()
                                                .position(|language| language == options.language())
                                        })
                                        .map_or(0, |index| index + 1),
                                )
                                .on_selection_changed(
                                    context.callback(TranslationViewMessage::LanguageSelected),
                                ),
                        ),
                )]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| TranslationViewMessage::DialogClosed))
                .into(),
        )
    }
}

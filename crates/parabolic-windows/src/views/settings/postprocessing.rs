use crate::{
    controls::{
        error::ErrorDialog,
        settings::{ContentAlignment, SettingsCard, SettingsExpander, SettingsLayout},
    },
    helpers::traits::ComboBoxExt,
};
use parabolic_core::{
    config,
    postprocessing::{Argument, Error, Executable, Step},
    translation,
};
use std::{rc::Rc, thread};
use windows_reactor::{
    Button, ComboBox, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, FontIcon, HorizontalAlignment, NumberBox,
    NumberBoxSpinButtonPlacementMode, Orientation, StackPanel, TextBlock, TextBox, TextWrapping,
    ThemeBrush, TooltipExt, View, ViewContext,
};

#[derive(Debug, Clone)]
enum ArgumentsViewMessage {
    AddRequested,
    ArgsChanged(Rc<str>),
    DialogClosed(ContentDialogResult),
    EditRequested(String),
    ErrorDialogClosed,
    ExecutableSelected(Option<usize>),
    ExpandedChanged(bool),
    NameChanged(Rc<str>),
    RemoveDialogClosed(ContentDialogResult),
    RemoveRequested(String),
    StepSelected(Option<usize>),
}

#[derive(Debug)]
enum ArgumentsViewSelection {
    New,
    Saved(String),
}

#[derive(Debug)]
pub enum PostprocessingViewMessage {
    CropAudioThumbnailsToggled(bool),
    DialogClosed,
    EmbedChaptersToggled(bool),
    EmbedMetadataToggled(bool),
    EmbedSubtitlesToggled(bool),
    EmbedThumbnailsToggled(bool),
    RemoveSourceDataToggled(bool),
    ThreadsChanged(Option<f64>),
}

#[derive(Debug, Default)]
struct ArgumentsView {
    args: String,
    error: Option<String>,
    executable: Executable,
    expanded: bool,
    name: String,
    name_taken: bool,
    removing: Option<String>,
    selection: Option<ArgumentsViewSelection>,
    step: Step,
}

#[derive(Debug)]
pub struct PostprocessingView {
    error: Option<String>,
}

impl ArgumentsView {
    fn add_argument(&mut self) {
        self.args.clear();
        self.executable = Executable::default();
        self.name.clear();
        self.selection = Some(ArgumentsViewSelection::New);
        self.step = Step::default();
    }

    fn confirm_argument_removal(&mut self, name: String) {
        self.removing = Some(name);
    }

    fn edit_argument(&mut self, name: String) {
        match config::postprocessing_options() {
            Ok(options) => {
                if let Some(argument) = options
                    .arguments()
                    .iter()
                    .find(|argument| argument.name() == name)
                {
                    self.args = argument.args().to_owned();
                    self.executable = argument.executable();
                    self.selection = Some(ArgumentsViewSelection::Saved(name.clone()));
                    self.step = argument.step();
                    self.name = name;
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn on_args_changed(&mut self, args: Rc<str>) {
        self.args = args.to_string();
    }

    fn on_dialog_closed(&mut self, result: ContentDialogResult) {
        let Some(selection) = self.selection.take() else {
            return;
        };
        if !matches!(result, ContentDialogResult::Primary) {
            self.name_taken = false;
            return;
        }
        match config::postprocessing_options() {
            Ok(mut options) => {
                let argument = Argument::new(
                    self.name.clone(),
                    self.step,
                    self.executable,
                    self.args.clone(),
                );
                if let Err(error) = match &selection {
                    ArgumentsViewSelection::New => options.add_argument(argument),
                    ArgumentsViewSelection::Saved(name) => options.update_argument(name, argument),
                } {
                    if matches!(error, Error::NameTaken) {
                        self.name_taken = true;
                        self.selection = Some(selection);
                    } else {
                        self.error = Some(error.to_string());
                    }
                } else if let Err(error) = config::set_postprocessing_options(options) {
                    self.error = Some(error.to_string());
                } else {
                    self.expanded = true;
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn on_error_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_executable_selected(&mut self, index: Option<usize>) {
        if let Some(executable) = ComboBox::selected_variant(index) {
            self.executable = executable;
        }
    }

    fn on_expanded_changed(&mut self, expanded: bool) {
        self.expanded = expanded;
    }

    fn on_name_changed(&mut self, name: Rc<str>) {
        self.name = name.to_string();
        self.name_taken = false;
    }

    fn on_remove_dialog_closed(&mut self, result: ContentDialogResult) {
        let Some(name) = self.removing.take() else {
            return;
        };
        if !matches!(result, ContentDialogResult::Primary) {
            return;
        }
        match config::postprocessing_options() {
            Ok(mut options) => {
                if let Err(error) = options.remove_argument(&name) {
                    self.error = Some(error.to_string());
                } else if let Err(error) = config::set_postprocessing_options(options) {
                    self.error = Some(error.to_string());
                }
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn on_step_selected(&mut self, index: Option<usize>) {
        if let Some(step) = ComboBox::selected_variant(index) {
            self.step = step;
        }
    }
}

impl Component for ArgumentsView {
    type Input = ContentAlignment;
    type Message = ArgumentsViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self::default()
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            ArgumentsViewMessage::AddRequested => self.add_argument(),
            ArgumentsViewMessage::ArgsChanged(args) => self.on_args_changed(args),
            ArgumentsViewMessage::DialogClosed(result) => self.on_dialog_closed(result),
            ArgumentsViewMessage::EditRequested(name) => self.edit_argument(name),
            ArgumentsViewMessage::ErrorDialogClosed => self.on_error_dialog_closed(),
            ArgumentsViewMessage::ExecutableSelected(index) => self.on_executable_selected(index),
            ArgumentsViewMessage::ExpandedChanged(expanded) => self.on_expanded_changed(expanded),
            ArgumentsViewMessage::NameChanged(name) => self.on_name_changed(name),
            ArgumentsViewMessage::RemoveDialogClosed(result) => {
                self.on_remove_dialog_closed(result)
            }
            ArgumentsViewMessage::RemoveRequested(name) => self.confirm_argument_removal(name),
            ArgumentsViewMessage::StepSelected(index) => self.on_step_selected(index),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::postprocessing_options().unwrap_or_default();
        View::from(
            SettingsExpander::new()
                .content_alignment(*alignment)
                .header(translation::_g("Arguments"))
                .description(translation::_g(
                    "Saved arguments can be chosen when adding a download.",
                ))
                .is_expanded(self.expanded)
                .on_is_expanded_changed(context.callback(ArgumentsViewMessage::ExpandedChanged))
                .content(
                    Button::new()
                        .automation_name(translation::_g("Add"))
                        .content(FontIcon::new().glyph("\u{E710}").font_size(16.0))
                        .on_click(context.message(ArgumentsViewMessage::AddRequested))
                        .tooltip(translation::_g("Add")),
                )
                .items(
                    options
                        .arguments()
                        .iter()
                        .map(|argument| {
                            SettingsCard::new()
                                .header(argument.name())
                                .description(argument.to_argument_string())
                                .content_alignment(*alignment)
                                .content(
                                    StackPanel::new()
                                        .orientation(Orientation::Horizontal)
                                        .spacing(8.0)
                                        .children((
                                            Button::new()
                                                .automation_name(translation::_g("Edit"))
                                                .content(
                                                    FontIcon::new()
                                                        .glyph("\u{E70F}")
                                                        .font_size(16.0),
                                                )
                                                .on_click(context.message(
                                                    ArgumentsViewMessage::EditRequested(
                                                        argument.name().to_owned(),
                                                    ),
                                                ))
                                                .tooltip(translation::_g("Edit")),
                                            Button::new()
                                                .automation_name(translation::_g("Remove"))
                                                .content(
                                                    FontIcon::new()
                                                        .glyph("\u{E738}")
                                                        .font_size(16.0),
                                                )
                                                .on_click(context.message(
                                                    ArgumentsViewMessage::RemoveRequested(
                                                        argument.name().to_owned(),
                                                    ),
                                                ))
                                                .tooltip(translation::_g("Remove")),
                                        )),
                                )
                        })
                        .chain(options.arguments().is_empty().then(|| {
                            SettingsCard::new().header(translation::_g("No saved arguments"))
                        })),
                ),
        )
        .content_dialog(if let Some(selection) = &self.selection {
            ContentDialog::new()
                .is_open(true)
                .title(match selection {
                    ArgumentsViewSelection::New => translation::_g("New Argument"),
                    ArgumentsViewSelection::Saved(_) => translation::_g("Edit Argument"),
                })
                .content(
                    StackPanel::new().spacing(8.0).width(320.0).children((
                        TextBox::new()
                            .header(translation::_g("Name"))
                            .text(&self.name)
                            .on_text_changed(context.callback(ArgumentsViewMessage::NameChanged)),
                        ComboBox::new()
                            .header(translation::_g("Postprocessor"))
                            .width(320.0)
                            .variants(self.step)
                            .on_selection_changed(
                                context.callback(ArgumentsViewMessage::StepSelected),
                            ),
                        ComboBox::new()
                            .header(translation::_g("Executable"))
                            .width(320.0)
                            .variants(self.executable)
                            .on_selection_changed(
                                context.callback(ArgumentsViewMessage::ExecutableSelected),
                            ),
                        TextBox::new()
                            .header(translation::_g("Arguments"))
                            .text(&self.args)
                            .on_text_changed(context.callback(ArgumentsViewMessage::ArgsChanged)),
                        TextBlock::new()
                            .text(if self.name_taken {
                                translation::_g("An argument with that name already exists")
                            } else {
                                String::new()
                            })
                            .font_size(12.0)
                            .foreground(ThemeBrush::SystemCritical)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                )
                .is_primary_button_enabled(
                    !self.name.trim().is_empty() && !self.args.trim().is_empty(),
                )
                .primary_button_text(match selection {
                    ArgumentsViewSelection::New => translation::_g("Add"),
                    ArgumentsViewSelection::Saved(_) => translation::_g("Save"),
                })
                .close_button_text(translation::_g("Cancel"))
                .default_button(ContentDialogButton::Primary)
                .on_closed(context.callback(ArgumentsViewMessage::DialogClosed))
        } else if let Some(name) = &self.removing {
            ContentDialog::new()
                .is_open(true)
                .title(translation::_g("Remove Argument?"))
                .content(
                    TextBlock::new()
                        .text(translation::_f(
                            "\"{0}\" will be permanently removed.",
                            &[name],
                        ))
                        .text_wrapping(TextWrapping::Wrap),
                )
                .primary_button_text(translation::_g("Remove"))
                .close_button_text(translation::_g("Cancel"))
                .default_button(ContentDialogButton::Close)
                .on_closed(context.callback(ArgumentsViewMessage::RemoveDialogClosed))
        } else {
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| ArgumentsViewMessage::ErrorDialogClosed))
                .into()
        })
    }
}

impl PostprocessingView {
    fn on_crop_audio_thumbnails_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_crop_audio_thumbnails(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_embed_chapters_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_embed_chapters(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_embed_metadata_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_embed_metadata(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_embed_subtitles_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_embed_subtitles(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_embed_thumbnails_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_embed_thumbnails(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_remove_source_data_toggled(&mut self, value: bool) {
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                options.set_remove_source_data(value);
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn on_threads_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = config::postprocessing_options()
                .and_then(|mut options| {
                    options.set_threads(value as i32);
                    config::set_postprocessing_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }
}

impl Component for PostprocessingView {
    type Input = ContentAlignment;
    type Message = PostprocessingViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::postprocessing_options()
                .err()
                .map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            PostprocessingViewMessage::CropAudioThumbnailsToggled(value) => {
                self.on_crop_audio_thumbnails_toggled(value)
            }
            PostprocessingViewMessage::DialogClosed => self.on_dialog_closed(),
            PostprocessingViewMessage::EmbedChaptersToggled(value) => {
                self.on_embed_chapters_toggled(value)
            }
            PostprocessingViewMessage::EmbedMetadataToggled(value) => {
                self.on_embed_metadata_toggled(value)
            }
            PostprocessingViewMessage::EmbedSubtitlesToggled(value) => {
                self.on_embed_subtitles_toggled(value)
            }
            PostprocessingViewMessage::EmbedThumbnailsToggled(value) => {
                self.on_embed_thumbnails_toggled(value)
            }
            PostprocessingViewMessage::RemoveSourceDataToggled(value) => {
                self.on_remove_source_data_toggled(value)
            }
            PostprocessingViewMessage::ThreadsChanged(value) => self.on_threads_changed(value),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::postprocessing_options().unwrap_or_default();
        View::from(
            SettingsLayout::new()
                .title(translation::_g("Postprocessing"))
                .cards([
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("FFmpeg Threads"))
                            .description(translation::_g(
                                "Limit how much of your processor is used while converting files.",
                            ))
                            .content_alignment(*alignment)
                            .content(
                                NumberBox::new()
                                    .width(140.0)
                                    .horizontal_alignment(HorizontalAlignment::Left)
                                    .automation_name(translation::_g("FFmpeg Threads"))
                                    .spin_button_placement_mode(
                                        NumberBoxSpinButtonPlacementMode::Inline,
                                    )
                                    .minimum(1.0)
                                    .maximum(f64::from(
                                        thread::available_parallelism()
                                            .map_or(1, |threads| threads.get() as i32),
                                    ))
                                    .small_change(1.0)
                                    .value(f64::from(options.threads()))
                                    .on_value_changed(
                                        context.callback(PostprocessingViewMessage::ThreadsChanged),
                                    ),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Embed Metadata"))
                            .description(translation::_g(
                                "Save details such as the title and artist inside a file.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.embed_metadata(),
                                context.callback(PostprocessingViewMessage::EmbedMetadataToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Remove Source Data"))
                            .description(translation::_g(
                                "Delete details in a file's metadata that show where it came from, such as its web address.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.remove_source_data(),
                                context
                                    .callback(PostprocessingViewMessage::RemoveSourceDataToggled),
                            ),
                    ),
                    View::from(
                        SettingsExpander::new()
                            .content_alignment(*alignment)
                            .header(translation::_g("Embed Thumbnails"))
                            .description(translation::_g(
                                "Add the cover image to a file, or save it separately if the file type cannot hold it.",
                            ))
                            .is_expanded(options.embed_thumbnails())
                            .toggle(
                                options.embed_thumbnails(),
                                context.callback(PostprocessingViewMessage::EmbedThumbnailsToggled),
                            )
                            .items([SettingsCard::new()
                                .header(translation::_g("Crop Audio Thumbnails"))
                                .description(translation::_g(
                                    "Trim the cover image of audio files into a square.",
                                ))
                                .content_alignment(*alignment)
                                .toggle(
                                    options.crop_audio_thumbnails(),
                                    context.callback(
                                        PostprocessingViewMessage::CropAudioThumbnailsToggled,
                                    ),
                                )
                                .is_enabled(options.embed_thumbnails())]),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Embed Chapters"))
                            .description(translation::_g(
                                "Add chapter markers to a file so you can jump between sections.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.embed_chapters(),
                                context.callback(PostprocessingViewMessage::EmbedChaptersToggled),
                            ),
                    ),
                    View::from(
                        SettingsCard::new()
                            .header(translation::_g("Embed Subtitles"))
                            .description(translation::_g(
                                "Subtitles are saved as separate files when this is off or the file type cannot hold them.",
                            ))
                            .content_alignment(*alignment)
                            .toggle(
                                options.embed_subtitles(),
                                context.callback(PostprocessingViewMessage::EmbedSubtitlesToggled),
                            ),
                    ),
                    View::component::<ArgumentsView>(*alignment),
                ]),
        )
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| PostprocessingViewMessage::DialogClosed))
                .into(),
        )
    }
}

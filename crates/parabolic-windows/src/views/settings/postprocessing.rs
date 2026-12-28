use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard, SettingsExpander},
};
use parabolic_core::{
    config,
    postprocessing::{Argument, Error, Executable, Step},
    translation,
};
use std::{rc::Rc, thread};
use strum::VariantArray;
use windows_reactor::{
    Button, ComboBox, Component, ComponentContext, ContentDialog, ContentDialogButton,
    ContentDialogExt, ContentDialogResult, FontIcon, FontWeight, Grid, GridLength,
    HorizontalAlignment, NumberBox, NumberBoxSpinButtonPlacementMode, Orientation,
    ScrollBarVisibility, ScrollViewer, StackPanel, TextBlock, TextBox, TextWrapping, ThemeBrush,
    Thickness, ToggleSwitch, TooltipExt, View, ViewContext,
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
    removing: Option<String>,
    selection: Option<ArgumentsViewSelection>,
    step: Step,
}

#[derive(Debug)]
pub struct PostprocessingView {
    error: Option<String>,
}

impl Component for ArgumentsView {
    type Input = ContentAlignment;
    type Message = ArgumentsViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self::default()
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            ArgumentsViewMessage::AddRequested => {
                self.args.clear();
                self.executable = Executable::default();
                self.name.clear();
                self.selection = Some(ArgumentsViewSelection::New);
                self.step = Step::default();
            }
            ArgumentsViewMessage::ArgsChanged(args) => self.args = args.to_string(),
            ArgumentsViewMessage::DialogClosed(result) => {
                let Some(selection) = self.selection.take() else {
                    return;
                };
                if !matches!(result, ContentDialogResult::Primary) {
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
                        if let Err(error) = match selection {
                            ArgumentsViewSelection::New => options.add_argument(argument),
                            ArgumentsViewSelection::Saved(name) => {
                                options.update_argument(&name, argument)
                            }
                        } {
                            self.error = Some(error.to_string());
                        } else if let Err(error) = config::set_postprocessing_options(options) {
                            self.error = Some(error.to_string());
                        } else {
                            self.expanded = true;
                        }
                    }
                    Err(error) => self.error = Some(error.to_string()),
                }
            }
            ArgumentsViewMessage::EditRequested(name) => match config::postprocessing_options() {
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
            },
            ArgumentsViewMessage::ErrorDialogClosed => self.error = None,
            ArgumentsViewMessage::ExecutableSelected(index) => {
                if let Some(executable) = index.and_then(|index| Executable::VARIANTS.get(index)) {
                    self.executable = *executable;
                }
            }
            ArgumentsViewMessage::ExpandedChanged(expanded) => self.expanded = expanded,
            ArgumentsViewMessage::NameChanged(name) => self.name = name.to_string(),
            ArgumentsViewMessage::RemoveDialogClosed(result) => {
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
            ArgumentsViewMessage::RemoveRequested(name) => self.removing = Some(name),
            ArgumentsViewMessage::StepSelected(index) => {
                if let Some(step) = index.and_then(|index| Step::VARIANTS.get(index)) {
                    self.step = *step;
                }
            }
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::postprocessing_options().unwrap_or_default();
        let invalid = self.selection.as_ref().and_then(|selection| {
            let mut options = config::postprocessing_options().unwrap_or_default();
            let argument = Argument::new(
                self.name.clone(),
                self.step,
                self.executable,
                self.args.clone(),
            );
            match selection {
                ArgumentsViewSelection::New => options.add_argument(argument),
                ArgumentsViewSelection::Saved(name) => options.update_argument(name, argument),
            }
            .err()
        });
        View::from(
            SettingsExpander::new()
                .content_alignment(*alignment)
                .header(translation::_g("Postprocessing Arguments"))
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
                            .items_source(Step::VARIANTS.iter().map(ToString::to_string))
                            .selected_index(
                                Step::VARIANTS.iter().position(|step| *step == self.step),
                            )
                            .on_selection_changed(
                                context.callback(ArgumentsViewMessage::StepSelected),
                            ),
                        ComboBox::new()
                            .header(translation::_g("Executable"))
                            .width(320.0)
                            .items_source(Executable::VARIANTS.iter().map(ToString::to_string))
                            .selected_index(
                                Executable::VARIANTS
                                    .iter()
                                    .position(|executable| *executable == self.executable),
                            )
                            .on_selection_changed(
                                context.callback(ArgumentsViewMessage::ExecutableSelected),
                            ),
                        TextBox::new()
                            .header(translation::_g("Arguments"))
                            .text(&self.args)
                            .on_text_changed(context.callback(ArgumentsViewMessage::ArgsChanged)),
                        TextBlock::new()
                            .text(match invalid {
                                Some(Error::EmptyArgs) => {
                                    translation::_g("The arguments of the argument cannot be empty")
                                }
                                Some(Error::EmptyName) => {
                                    translation::_g("The name of the argument cannot be empty")
                                }
                                Some(Error::NameTaken) => {
                                    translation::_g("An argument with that name already exists")
                                }
                                Some(Error::NotFound) => {
                                    translation::_g("An argument with that name does not exist")
                                }
                                None => String::new(),
                            })
                            .font_size(12.0)
                            .foreground(ThemeBrush::SystemCritical)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                )
                .is_primary_button_enabled(invalid.is_none())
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
                            "\"{}\" will be permanently removed.",
                            &[name],
                        ))
                        .text_wrapping(TextWrapping::Wrap),
                )
                .primary_button_text(translation::_g("Remove"))
                .close_button_text(translation::_g("Cancel"))
                .default_button(ContentDialogButton::Close)
                .on_closed(context.callback(ArgumentsViewMessage::RemoveDialogClosed))
        } else {
            error::dialog(
                self.error.as_deref(),
                context.callback(|_| ArgumentsViewMessage::ErrorDialogClosed),
            )
        })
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
        self.error = config::postprocessing_options()
            .and_then(|mut options| {
                match message {
                    PostprocessingViewMessage::CropAudioThumbnailsToggled(value) => {
                        options.set_crop_audio_thumbnails(value)
                    }
                    PostprocessingViewMessage::DialogClosed => return Ok(()),
                    PostprocessingViewMessage::EmbedChaptersToggled(value) => {
                        options.set_embed_chapters(value)
                    }
                    PostprocessingViewMessage::EmbedMetadataToggled(value) => {
                        options.set_embed_metadata(value)
                    }
                    PostprocessingViewMessage::EmbedSubtitlesToggled(value) => {
                        options.set_embed_subtitles(value)
                    }
                    PostprocessingViewMessage::EmbedThumbnailsToggled(value) => {
                        options.set_embed_thumbnails(value)
                    }
                    PostprocessingViewMessage::RemoveSourceDataToggled(value) => {
                        options.set_remove_source_data(value)
                    }
                    PostprocessingViewMessage::ThreadsChanged(value) => match value {
                        Some(value) => options.set_threads(value as i32),
                        None => return Ok(()),
                    },
                }
                config::set_postprocessing_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::postprocessing_options().unwrap_or_default();
        View::from(
            Grid::new().rows([GridLength::Auto, GridLength::STAR]).children((
                StackPanel::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .max_width(1000.0)
                    .children((TextBlock::new()
                        .text(translation::_g("Postprocessing"))
                        .font_size(28.0)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .text_wrapping(TextWrapping::Wrap),)),
                ScrollViewer::new()
                    .grid_row(1)
                    .horizontal_scroll_bar_visibility(ScrollBarVisibility::Disabled)
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        Grid::new().children((StackPanel::new()
                            .spacing(4.0)
                            .margin(Thickness::new(24.0, 0.0, 24.0, 24.0))
                            .max_width(1000.0)
                            .children((
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("FFmpeg Threads"))
                                        .description(translation::_g("Limit how much of your processor is used while converting files."))
                                        .content_alignment(*alignment)
                                        .content(
                                            NumberBox::new()
                                                .width(140.0)
                                                .horizontal_alignment(HorizontalAlignment::Left)
                                                .automation_name(translation::_g("FFmpeg Threads"))
                                                .spin_button_placement_mode(NumberBoxSpinButtonPlacementMode::Inline)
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
                                        .description(translation::_g("Save details such as the title and artist inside a file."))
                                        .content_alignment(*alignment)
                                        .content(
                                            ToggleSwitch::new()
                                                .min_width(0.0)
                                                .automation_name(translation::_g("Embed Metadata"))
                                                .on_content(translation::_g("On"))
                                                .off_content(translation::_g("Off"))
                                                .is_on(options.embed_metadata())
                                                .on_toggled(
                                                    context.callback(PostprocessingViewMessage::EmbedMetadataToggled),
                                                ),
                                        ),
                                ),
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Remove Source Data"))
                                        .description(translation::_g("Delete details in a file's metadata that show where it came from, such as its web address."))
                                        .content_alignment(*alignment)
                                        .content(
                                            ToggleSwitch::new()
                                                .min_width(0.0)
                                                .automation_name(translation::_g("Remove Source Data"))
                                                .on_content(translation::_g("On"))
                                                .off_content(translation::_g("Off"))
                                                .is_on(options.remove_source_data())
                                                .on_toggled(
                                                    context
                                                        .callback(PostprocessingViewMessage::RemoveSourceDataToggled),
                                                ),
                                        ),
                                ),
                                View::from(
                                    SettingsExpander::new()
                                        .content_alignment(*alignment)
                                        .header(translation::_g("Embed Thumbnails"))
                                        .description(translation::_g("Add the cover image to a file, or save it separately if the file type cannot hold it."))
                                        .is_expanded(options.embed_thumbnails())
                                        .content(
                                            ToggleSwitch::new()
                                                .min_width(0.0)
                                                .automation_name(translation::_g("Embed Thumbnails"))
                                                .on_content(translation::_g("On"))
                                                .off_content(translation::_g("Off"))
                                                .is_on(options.embed_thumbnails())
                                                .on_toggled(
                                                    context.callback(PostprocessingViewMessage::EmbedThumbnailsToggled),
                                                ),
                                        )
                                        .items([SettingsCard::new()
                                            .header(translation::_g("Crop Audio Thumbnails"))
                                            .description(translation::_g("Trim the cover image of audio files into a square."))
                                            .content_alignment(*alignment)
                                            .content(
                                                ToggleSwitch::new()
                                                    .min_width(0.0)
                                                    .automation_name(translation::_g("Crop Audio Thumbnails"))
                                                    .is_enabled(options.embed_thumbnails())
                                                    .on_content(translation::_g("On"))
                                                    .off_content(translation::_g("Off"))
                                                    .is_on(options.crop_audio_thumbnails())
                                                    .on_toggled(context.callback(
                                                        PostprocessingViewMessage::CropAudioThumbnailsToggled,
                                                    )),
                                            )
                                            .is_enabled(options.embed_thumbnails())]),
                                ),
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Embed Chapters"))
                                        .description(translation::_g("Add chapter markers to a file so you can jump between sections."))
                                        .content_alignment(*alignment)
                                        .content(
                                            ToggleSwitch::new()
                                                .min_width(0.0)
                                                .automation_name(translation::_g("Embed Chapters"))
                                                .on_content(translation::_g("On"))
                                                .off_content(translation::_g("Off"))
                                                .is_on(options.embed_chapters())
                                                .on_toggled(
                                                    context.callback(PostprocessingViewMessage::EmbedChaptersToggled),
                                                ),
                                        ),
                                ),
                                View::from(
                                    SettingsCard::new()
                                        .header(translation::_g("Embed Subtitles"))
                                        .description(translation::_g("Subtitles are saved as separate files when this is off or the file type cannot hold them."))
                                        .content_alignment(*alignment)
                                        .content(
                                            ToggleSwitch::new()
                                                .min_width(0.0)
                                                .automation_name(translation::_g("Embed Subtitles"))
                                                .on_content(translation::_g("On"))
                                                .off_content(translation::_g("Off"))
                                                .is_on(options.embed_subtitles())
                                                .on_toggled(
                                                    context.callback(PostprocessingViewMessage::EmbedSubtitlesToggled),
                                                ),
                                        ),
                                ),
                                View::component::<ArgumentsView>(*alignment),
                            )),)),
                    ),
            )),
        )
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| PostprocessingViewMessage::DialogClosed),
        ))
    }
}

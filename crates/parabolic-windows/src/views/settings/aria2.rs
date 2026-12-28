use crate::controls::{
    error,
    settings::{ContentAlignment, SettingsCard, SettingsExpander},
};
use parabolic_core::{config, translation};
use windows_reactor::{
    Component, ComponentContext, ContentDialogExt, FontWeight, Grid, GridLength,
    HorizontalAlignment, NumberBox, NumberBoxSpinButtonPlacementMode, ScrollBarVisibility,
    ScrollViewer, StackPanel, TextBlock, TextWrapping, Thickness, ToggleSwitch, View, ViewContext,
};

#[derive(Debug)]
pub enum Aria2ViewMessage {
    DialogClosed,
    MaxConnectionsChanged(Option<f64>),
    MinSplitSizeChanged(Option<f64>),
    UseAriaToggled(bool),
}

#[derive(Debug)]
pub struct Aria2View {
    error: Option<String>,
}

impl Component for Aria2View {
    type Input = ContentAlignment;
    type Message = Aria2ViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::aria2_options().err().map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        self.error = config::aria2_options()
            .and_then(|mut options| {
                match message {
                    Aria2ViewMessage::DialogClosed => return Ok(()),
                    Aria2ViewMessage::MaxConnectionsChanged(value) => match value {
                        Some(value) => options.set_max_connections_per_server(value as i32),
                        None => return Ok(()),
                    },
                    Aria2ViewMessage::MinSplitSizeChanged(value) => match value {
                        Some(value) => options.set_min_split_size(value as i32),
                        None => return Ok(()),
                    },
                    Aria2ViewMessage::UseAriaToggled(value) => options.set_use_aria(value),
                }
                config::set_aria2_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::aria2_options().unwrap_or_default();
        View::from(
            Grid::new()
                .rows([GridLength::Auto, GridLength::STAR])
                .children((
                StackPanel::new()
                    .grid_row(0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 16.0))
                    .max_width(1000.0)
                    .children((TextBlock::new()
                        .text(translation::_g("aria2"))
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
                            .children((View::from(
                                SettingsExpander::new()
                                    .content_alignment(*alignment)
                                    .header(translation::_g("Use aria2c"))
                                    .description(translation::_g("Download with aria2c, which can be faster in some regions."))
                                    .is_expanded(options.use_aria())
                                    .content(
                                        ToggleSwitch::new()
                                            .min_width(0.0)
                                            .automation_name(translation::_g("Use aria2c"))
                                            .on_content(translation::_g("On"))
                                            .off_content(translation::_g("Off"))
                                            .is_on(options.use_aria())
                                            .on_toggled(
                                                context.callback(Aria2ViewMessage::UseAriaToggled),
                                            ),
                                    )
                                    .items([
                                        SettingsCard::new()
                                            .header(translation::_g("Max Connections per Server"))
                                            .description(translation::_g("The most connections opened to one server at once."))
                                            .content_alignment(*alignment)
                                            .content(
                                                NumberBox::new()
                                                    .width(140.0)
                                                    .horizontal_alignment(HorizontalAlignment::Left)
                                                    .automation_name(translation::_g("Max Connections per Server"))
                                                    .is_enabled(options.use_aria())
                                                    .spin_button_placement_mode(
                                                        NumberBoxSpinButtonPlacementMode::Inline,
                                                    )
                                                    .minimum(1.0)
                                                    .maximum(16.0)
                                                    .small_change(1.0)
                                                    .value(f64::from(
                                                        options.max_connections_per_server(),
                                                    ))
                                                    .on_value_changed(context.callback(
                                                        Aria2ViewMessage::MaxConnectionsChanged,
                                                    )),
                                            )
                                            .is_enabled(options.use_aria()),
                                        SettingsCard::new()
                                            .header(translation::_g("Minimum Split Size (MiB)"))
                                            .description(translation::_g("Files smaller than twice this size are not split."))
                                            .content_alignment(*alignment)
                                            .content(
                                                NumberBox::new()
                                                    .width(140.0)
                                                    .horizontal_alignment(HorizontalAlignment::Left)
                                                    .automation_name(translation::_g("Minimum Split Size (MiB)"))
                                                    .is_enabled(options.use_aria())
                                                    .spin_button_placement_mode(
                                                        NumberBoxSpinButtonPlacementMode::Inline,
                                                    )
                                                    .minimum(1.0)
                                                    .maximum(1024.0)
                                                    .small_change(1.0)
                                                    .value(f64::from(options.min_split_size()))
                                                    .on_value_changed(context.callback(
                                                        Aria2ViewMessage::MinSplitSizeChanged,
                                                    )),
                                            )
                                            .is_enabled(options.use_aria()),
                                    ]),
                            ),)),)),
                    ),
            )),
        )
        .content_dialog(error::dialog(
            self.error.as_deref(),
            context.callback(|_| Aria2ViewMessage::DialogClosed),
        ))
    }
}

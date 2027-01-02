pub mod aria2;
pub mod discovery;
pub mod download;
pub mod history;
pub mod language;
pub mod network;
pub mod postprocessing;
pub mod update;
pub mod window;

use crate::{
    controls::settings::ContentAlignment,
    views::settings::{
        aria2::Aria2View, discovery::DiscoveryView, download::DownloadView, history::HistoryView,
        language::TranslationView, network::NetworkView, postprocessing::PostprocessingView,
        update::UpdateView, window::WindowView,
    },
};
use parabolic_core::translation;
use std::rc::Rc;
use windows_reactor::{
    Callback, Component, ComponentContext, Icon, NavigationView, NavigationViewBackButtonVisible,
    NavigationViewItem, NavigationViewPaneDisplayMode, Thickness, View, ViewContext,
};

#[derive(Debug)]
pub enum SettingsPageMessage {
    SectionSelected(Option<Rc<str>>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsPageSection {
    Aria2,
    Discovery,
    Download,
    History,
    Network,
    Postprocessing,
    Translation,
    Update,
    Window,
}

#[derive(Debug)]
pub struct SettingsPage {
    section: SettingsPageSection,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsPageInput {
    alignment: ContentAlignment,
    theme_changed: Callback<()>,
}

impl SettingsPage {
    fn on_section_selected(&mut self, tag: Option<&str>) {
        self.section = match tag {
            Some("aria2") => SettingsPageSection::Aria2,
            Some("discovery") => SettingsPageSection::Discovery,
            Some("download") => SettingsPageSection::Download,
            Some("history") => SettingsPageSection::History,
            Some("network") => SettingsPageSection::Network,
            Some("postprocessing") => SettingsPageSection::Postprocessing,
            Some("translation") => SettingsPageSection::Translation,
            Some("update") => SettingsPageSection::Update,
            Some("window") => SettingsPageSection::Window,
            _ => return,
        };
    }
}

impl Component for SettingsPage {
    type Input = SettingsPageInput;
    type Message = SettingsPageMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            section: SettingsPageSection::Window,
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            SettingsPageMessage::SectionSelected(tag) => self.on_section_selected(tag.as_deref()),
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        NavigationView::new()
            .margin(Thickness::new(0.0, -1.0, 0.0, 0.0))
            .pane_display_mode(NavigationViewPaneDisplayMode::Left)
            .open_pane_length(220.0)
            .is_pane_toggle_button_visible(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .is_settings_visible(false)
            .menu_items((
                NavigationViewItem::new()
                    .tag("window")
                    .content(translation::_g("Window"))
                    .icon(Icon::font("\u{E771}"))
                    .is_selected(self.section == SettingsPageSection::Window),
                NavigationViewItem::new()
                    .tag("translation")
                    .content(translation::_g("Language"))
                    .icon(Icon::font("\u{F2B7}"))
                    .is_selected(self.section == SettingsPageSection::Translation),
                NavigationViewItem::new()
                    .tag("discovery")
                    .content(translation::_g("Discovery"))
                    .icon(Icon::font("\u{E721}"))
                    .is_selected(self.section == SettingsPageSection::Discovery),
                NavigationViewItem::new()
                    .tag("download")
                    .content(translation::_g("Downloads"))
                    .icon(Icon::font("\u{E896}"))
                    .is_selected(self.section == SettingsPageSection::Download),
                NavigationViewItem::new()
                    .tag("postprocessing")
                    .content(translation::_g("Postprocessing"))
                    .icon(Icon::font("\u{E90F}"))
                    .is_selected(self.section == SettingsPageSection::Postprocessing),
                NavigationViewItem::new()
                    .tag("history")
                    .content(translation::_g("History"))
                    .icon(Icon::font("\u{E81C}"))
                    .is_selected(self.section == SettingsPageSection::History),
                NavigationViewItem::new()
                    .tag("network")
                    .content(translation::_g("Network"))
                    .icon(Icon::font("\u{E774}"))
                    .is_selected(self.section == SettingsPageSection::Network),
                NavigationViewItem::new()
                    .tag("aria2")
                    .content(translation::_g("aria2"))
                    .icon(Icon::font("\u{E756}"))
                    .is_selected(self.section == SettingsPageSection::Aria2),
                NavigationViewItem::new()
                    .tag("update")
                    .content(translation::_g("Updates"))
                    .icon(Icon::font("\u{E895}"))
                    .is_selected(self.section == SettingsPageSection::Update),
            ))
            .content(match self.section {
                SettingsPageSection::Aria2 => View::component::<Aria2View>(input.alignment()),
                SettingsPageSection::Discovery => {
                    View::component::<DiscoveryView>(input.alignment())
                }
                SettingsPageSection::Download => View::component::<DownloadView>(input.alignment()),
                SettingsPageSection::History => View::component::<HistoryView>(input.alignment()),
                SettingsPageSection::Network => View::component::<NetworkView>(input.alignment()),
                SettingsPageSection::Postprocessing => {
                    View::component::<PostprocessingView>(input.alignment())
                }
                SettingsPageSection::Translation => {
                    View::component::<TranslationView>(input.alignment())
                }
                SettingsPageSection::Update => View::component::<UpdateView>(input.alignment()),
                SettingsPageSection::Window => View::component::<WindowView>(input.clone()),
            })
            .on_selected_tag_changed(context.callback(SettingsPageMessage::SectionSelected))
            .into()
    }
}

impl SettingsPageInput {
    pub const fn new(alignment: ContentAlignment, theme_changed: Callback<()>) -> Self {
        Self {
            alignment,
            theme_changed,
        }
    }

    pub const fn alignment(&self) -> ContentAlignment {
        self.alignment
    }

    pub const fn theme_changed(&self) -> &Callback<()> {
        &self.theme_changed
    }
}

pub mod aria2;
pub mod discovery;
pub mod download;
pub mod history;
pub mod network;
pub mod postprocessing;
pub mod translation;
pub mod update;
pub mod window;

use crate::{
    controls::settings::ContentAlignment,
    views::settings::{
        aria2::Aria2View, discovery::DiscoveryView, download::DownloadView, history::HistoryView,
        network::NetworkView, postprocessing::PostprocessingView, translation::TranslationView,
        update::UpdateView, window::WindowView,
    },
};
use parabolic_core::translation::_g;
use std::rc::Rc;
use windows_reactor::{
    Callback, Component, ComponentContext, Icon, NavigationView, NavigationViewBackButtonVisible,
    NavigationViewItem, NavigationViewPaneDisplayMode, Thickness, View, ViewContext, WindowSize,
};

#[derive(Debug)]
pub enum SettingsPageMessage {
    SectionSelected(Option<Rc<str>>),
    WindowResized(f64),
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
    alignment: ContentAlignment,
    section: SettingsPageSection,
}

impl Component for SettingsPage {
    type Input = Callback<()>;
    type Message = SettingsPageMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            alignment: ContentAlignment::Right,
            section: SettingsPageSection::Window,
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            SettingsPageMessage::SectionSelected(tag) => {
                self.section = match tag.as_deref() {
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
                }
            }
            SettingsPageMessage::WindowResized(width) => {
                self.alignment = if width < 792.0 {
                    ContentAlignment::Vertical
                } else {
                    ContentAlignment::Right
                }
            }
        }
    }

    fn view(&self, input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        context.on_window_size(
            context.callback(|size: WindowSize| SettingsPageMessage::WindowResized(size.width)),
        );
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
                    .content(_g("Window"))
                    .icon(Icon::font("\u{E771}"))
                    .is_selected(self.section == SettingsPageSection::Window),
                NavigationViewItem::new()
                    .tag("translation")
                    .content(_g("Translation"))
                    .icon(Icon::font("\u{F2B7}"))
                    .is_selected(self.section == SettingsPageSection::Translation),
                NavigationViewItem::new()
                    .tag("discovery")
                    .content(_g("Discovery"))
                    .icon(Icon::font("\u{E721}"))
                    .is_selected(self.section == SettingsPageSection::Discovery),
                NavigationViewItem::new()
                    .tag("download")
                    .content(_g("Downloads"))
                    .icon(Icon::font("\u{E896}"))
                    .is_selected(self.section == SettingsPageSection::Download),
                NavigationViewItem::new()
                    .tag("postprocessing")
                    .content(_g("Postprocessing"))
                    .icon(Icon::font("\u{E90F}"))
                    .is_selected(self.section == SettingsPageSection::Postprocessing),
                NavigationViewItem::new()
                    .tag("history")
                    .content(_g("History"))
                    .icon(Icon::font("\u{E81C}"))
                    .is_selected(self.section == SettingsPageSection::History),
                NavigationViewItem::new()
                    .tag("network")
                    .content(_g("Network"))
                    .icon(Icon::font("\u{E774}"))
                    .is_selected(self.section == SettingsPageSection::Network),
                NavigationViewItem::new()
                    .tag("aria2")
                    .content(_g("aria2"))
                    .icon(Icon::font("\u{E756}"))
                    .is_selected(self.section == SettingsPageSection::Aria2),
                NavigationViewItem::new()
                    .tag("update")
                    .content(_g("Updates"))
                    .icon(Icon::font("\u{E895}"))
                    .is_selected(self.section == SettingsPageSection::Update),
            ))
            .content(match self.section {
                SettingsPageSection::Aria2 => View::component::<Aria2View>(self.alignment),
                SettingsPageSection::Discovery => View::component::<DiscoveryView>(self.alignment),
                SettingsPageSection::Download => View::component::<DownloadView>(self.alignment),
                SettingsPageSection::History => View::component::<HistoryView>(self.alignment),
                SettingsPageSection::Network => View::component::<NetworkView>(self.alignment),
                SettingsPageSection::Postprocessing => {
                    View::component::<PostprocessingView>(self.alignment)
                }
                SettingsPageSection::Translation => {
                    View::component::<TranslationView>(self.alignment)
                }
                SettingsPageSection::Update => View::component::<UpdateView>(self.alignment),
                SettingsPageSection::Window => {
                    View::component::<WindowView>((input.clone(), self.alignment))
                }
            })
            .on_selected_tag_changed(context.callback(SettingsPageMessage::SectionSelected))
            .into()
    }
}

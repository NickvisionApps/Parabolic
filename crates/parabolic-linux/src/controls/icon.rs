use crate::helpers::traits::PrbImageExt;
use adw::{
    glib::{self, Object, clone, subclass::Signal},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::translation;
use std::{cell::RefCell, sync::OnceLock};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbIconRow {
        default_icon: RefCell<String>,
        icon: RefCell<String>,
        image: gtk::Image,
        menu_button: gtk::MenuButton,
    }

    impl PrbIconRow {
        pub fn default_icon(&self) -> String {
            self.default_icon.borrow().clone()
        }

        pub fn set_default_icon(&self, value: impl Into<String>) {
            self.default_icon.replace(value.into());
        }

        pub fn icon(&self) -> String {
            self.icon.borrow().clone()
        }

        pub fn set_icon(&self, value: impl Into<String>) {
            self.icon.replace(value.into());
        }

        pub fn image(&self) -> &gtk::Image {
            &self.image
        }

        pub fn menu_button(&self) -> &gtk::MenuButton {
            &self.menu_button
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbIconRow {
        type ParentType = adw::ActionRow;
        type Type = super::PrbIconRow;

        const NAME: &'static str = "PrbIconRow";
    }

    impl ActionRowImpl for PrbIconRow {}

    impl ListBoxRowImpl for PrbIconRow {}

    impl ObjectImpl for PrbIconRow {
        fn constructed(&self) {
            self.parent_constructed();
            let this = self.obj().clone();
            let mut names: Vec<_> = gtk::IconTheme::for_display(&this.display())
                .icon_names()
                .into_iter()
                .filter(|name| name.ends_with("-symbolic"))
                .collect();
            names.sort();
            let model = gtk::StringList::new(&[]);
            for name in &names {
                model.append(name);
            }
            let search_entry = gtk::SearchEntry::builder()
                .placeholder_text(translation::_g("Search icons…"))
                .build();
            let filter = gtk::CustomFilter::new(clone!(
                #[weak]
                search_entry,
                #[upgrade_or]
                true,
                move |item| {
                    item.downcast_ref::<gtk::StringObject>()
                        .is_some_and(|item| {
                            let name = item.string().replace("-symbolic", "").replace('-', " ");
                            search_entry
                                .text()
                                .to_lowercase()
                                .split_whitespace()
                                .all(|word| name.contains(word))
                        })
                }
            ));
            let filter_model = gtk::FilterListModel::new(Some(model), Some(filter.clone()));
            let stack = gtk::Stack::new();
            search_entry.connect_search_changed(clone!(
                #[weak]
                this,
                #[weak]
                filter,
                #[weak]
                filter_model,
                #[weak]
                stack,
                move |_| this.on_search_changed(&filter, &filter_model, &stack)
            ));
            let factory = gtk::SignalListItemFactory::new();
            factory.connect_setup(clone!(
                #[weak]
                this,
                move |_, item| this.on_item_setup(item)
            ));
            factory.connect_bind(clone!(
                #[weak]
                this,
                move |_, item| this.on_item_bound(item)
            ));
            let grid_view = gtk::GridView::new(
                Some(gtk::NoSelection::new(Some(filter_model))),
                Some(factory),
            );
            grid_view.set_max_columns(7);
            grid_view.set_min_columns(7);
            grid_view.set_single_click_activate(true);
            grid_view.connect_activate(clone!(
                #[weak]
                this,
                move |grid_view, position| this.select_icon(grid_view, position)
            ));
            let content = gtk::Box::new(gtk::Orientation::Vertical, 6);
            content.append(&search_entry);
            stack.add_named(
                &gtk::ScrolledWindow::builder()
                    .child(&grid_view)
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .width_request(280)
                    .height_request(260)
                    .build(),
                Some("icons"),
            );
            let no_results_page = adw::StatusPage::builder()
                .icon_name("edit-find-symbolic")
                .title(translation::_g("No Results Found"))
                .build();
            no_results_page.add_css_class("compact");
            stack.add_named(&no_results_page, Some("no-results"));
            content.append(&stack);
            let popover = gtk::Popover::builder().child(&content).build();
            popover.connect_show(clone!(
                #[weak]
                this,
                #[weak]
                search_entry,
                move |_| this.on_popover_shown(&search_entry)
            ));
            let button_content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            button_content.append(&self.image);
            button_content.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
            self.menu_button.set_child(Some(&button_content));
            self.menu_button.set_popover(Some(&popover));
            self.menu_button
                .set_tooltip_text(Some(&translation::_g("Choose Icon")));
            self.menu_button.set_valign(gtk::Align::Center);
            self.menu_button.add_css_class("flat");
            this.add_suffix(&self.menu_button);
            this.set_activatable_widget(Some(&self.menu_button));
            this.set_title(&translation::_g("Icon"));
        }

        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder("icon-selected").build()])
        }
    }

    impl PreferencesRowImpl for PrbIconRow {}

    impl WidgetImpl for PrbIconRow {}
}

glib::wrapper! {
    pub struct PrbIconRow(ObjectSubclass<imp::PrbIconRow>)
        @extends adw::ActionRow, adw::PreferencesRow, gtk::ListBoxRow, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}

impl PrbIconRow {
    pub fn connect_icon_selected(&self, callback: impl Fn() + 'static) {
        self.connect_local("icon-selected", false, move |_| {
            callback();
            None
        });
    }

    pub fn icon(&self) -> String {
        self.imp().icon()
    }

    pub fn set_icon(&self, value: &str) {
        let default_icon = self.imp().default_icon();
        let value = if value.is_empty() {
            &default_icon
        } else {
            value
        };
        self.imp().set_icon(value);
        self.imp().image().set_icon_name_or(value, &default_icon);
    }

    fn on_item_bound(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>()
            && let Some(name) = item.item().and_downcast::<gtk::StringObject>()
            && let Some(image) = item.child().and_downcast::<gtk::Image>()
        {
            image.set_icon_name(Some(&name.string()));
            image.set_tooltip_text(Some(&name.string()));
            item.set_accessible_label(&name.string());
        }
    }

    fn on_item_setup(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            item.set_child(Some(&gtk::Image::new()));
        }
    }

    fn on_popover_shown(&self, search_entry: &gtk::SearchEntry) {
        search_entry.set_text("");
        search_entry.grab_focus();
    }

    fn on_search_changed(
        &self,
        filter: &gtk::CustomFilter,
        filter_model: &gtk::FilterListModel,
        stack: &gtk::Stack,
    ) {
        filter.changed(gtk::FilterChange::Different);
        stack.set_visible_child_name(if filter_model.n_items() == 0 {
            "no-results"
        } else {
            "icons"
        });
    }

    fn select_icon(&self, grid_view: &gtk::GridView, position: u32) {
        if let Some(name) = grid_view
            .model()
            .and_then(|model| model.item(position))
            .and_downcast::<gtk::StringObject>()
        {
            self.set_icon(&name.string());
            self.imp().menu_button().popdown();
            self.emit_by_name::<()>("icon-selected", &[]);
        }
    }

    pub fn set_default_icon(&self, value: impl Into<String>) {
        self.imp().set_default_icon(value);
        self.set_icon(&self.icon());
    }
}

impl Default for PrbIconRow {
    fn default() -> Self {
        Object::new()
    }
}

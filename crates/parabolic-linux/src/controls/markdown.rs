use crate::helpers::traits::PrbButtonExt;
use adw::{
    gio,
    glib::{self, Object},
    prelude::*,
    subclass::prelude::*,
};
use pulldown_cmark::{Event, Parser, Tag, TagEnd, html};
use std::{cell::Cell, fmt::Write, rc::Rc};

pub mod imp {
    use adw::{glib, prelude::*, subclass::prelude::*};
    use gtk::pango;

    #[derive(Debug, Default)]
    pub struct PrbMarkdownDialog {
        button: gtk::Button,
        header_bar: adw::HeaderBar,
        label: gtk::Label,
        link_button: gtk::LinkButton,
        status_page: adw::StatusPage,
    }

    impl PrbMarkdownDialog {
        pub const fn button(&self) -> &gtk::Button {
            &self.button
        }

        pub const fn header_bar(&self) -> &adw::HeaderBar {
            &self.header_bar
        }

        pub const fn label(&self) -> &gtk::Label {
            &self.label
        }

        pub const fn link_button(&self) -> &gtk::LinkButton {
            &self.link_button
        }

        pub const fn status_page(&self) -> &adw::StatusPage {
            &self.status_page
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbMarkdownDialog {
        type ParentType = adw::Dialog;
        type Type = super::PrbMarkdownDialog;

        const NAME: &'static str = "PrbMarkdownDialog";
    }

    impl AdwDialogImpl for PrbMarkdownDialog {}

    impl ObjectImpl for PrbMarkdownDialog {
        fn constructed(&self) {
            self.parent_constructed();
            self.header_bar.set_show_end_title_buttons(false);
            self.header_bar.set_show_start_title_buttons(false);
            self.header_bar.set_show_title(false);
            self.label.set_wrap(true);
            self.label.set_wrap_mode(pango::WrapMode::WordChar);
            self.label.set_xalign(0.0);
            let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
            content.append(&self.label);
            self.link_button.set_halign(gtk::Align::Start);
            self.link_button.set_visible(false);
            content.append(&self.link_button);
            self.status_page.set_child(Some(&content));
            self.status_page.add_css_class("compact");
            self.button.add_css_class("suggested-action");
            self.header_bar.pack_end(&self.button);
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&self.header_bar);
            toolbar_view.set_content(Some(&self.status_page));
            self.obj().set_child(Some(&toolbar_view));
        }
    }

    impl WidgetImpl for PrbMarkdownDialog {}
}

glib::wrapper! {
    pub struct PrbMarkdownDialog(ObjectSubclass<imp::PrbMarkdownDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbMarkdownDialog {
    pub fn new(
        icon_name: &str,
        title: &str,
        description: &str,
        markdown: &str,
        button_label: &str,
        cancellable: bool,
    ) -> Self {
        let this: Self = Object::builder()
            .property("title", title)
            .property("content-height", 600)
            .property("content-width", 500)
            .build();
        this.imp().status_page().set_icon_name(Some(icon_name));
        this.imp().status_page().set_title(title);
        this.imp().status_page().set_description(Some(description));
        let mut markup = String::new();
        for event in Parser::new(markdown) {
            match event {
                Event::Code(text) => {
                    write!(markup, "<tt>{}</tt>", glib::markup_escape_text(&text)).ok();
                }
                Event::End(TagEnd::CodeBlock | TagEnd::Item | TagEnd::List(_)) => {
                    markup += "\n";
                }
                Event::End(TagEnd::Emphasis) => markup += "</i>",
                Event::End(TagEnd::Heading(_)) => markup += "</b>\n\n",
                Event::End(TagEnd::Paragraph) => markup += "\n\n",
                Event::End(TagEnd::Strong) => markup += "</b>",
                Event::HardBreak | Event::SoftBreak => markup += " ",
                Event::Start(Tag::Emphasis) => markup += "<i>",
                Event::Start(Tag::Heading { .. } | Tag::Strong) => markup += "<b>",
                Event::Start(Tag::Item) => markup += "\u{2022} ",
                Event::Start(Tag::List(_)) => {
                    if !markup.is_empty() && !markup.ends_with('\n') {
                        markup += "\n";
                    }
                }
                Event::Text(text) => markup += &glib::markup_escape_text(&text),
                Event::DisplayMath(_)
                | Event::End(_)
                | Event::FootnoteReference(_)
                | Event::Html(_)
                | Event::InlineHtml(_)
                | Event::InlineMath(_)
                | Event::Rule
                | Event::Start(_)
                | Event::TaskListMarker(_) => {}
            }
        }
        this.imp().label().set_markup(markup.trim_end());
        this.imp().button().set_label(button_label);
        if cancellable {
            let cancel_button = gtk::Button::with_cancel(&this);
            this.imp().header_bar().pack_start(&cancel_button);
            this.set_focus(Some(&cancel_button));
        } else {
            this.set_focus(Some(this.imp().button()));
        }
        this
    }

    pub fn choose(&self, parent: &impl IsA<gtk::Widget>) -> glib::JoinHandle<bool> {
        let response = gio::GioFuture::new(self, |this, _, result| {
            let result = Rc::new(Cell::new(Some(result)));
            this.imp().button().connect_clicked(glib::clone!(
                #[weak]
                this,
                #[strong]
                result,
                move |_| this.confirm(&result)
            ));
            this.connect_closed(move |_| {
                if let Some(result) = result.take() {
                    result.resolve(false);
                }
            });
        });
        self.present(Some(parent));
        glib::spawn_future_local(response)
    }

    fn confirm(&self, result: &Cell<Option<gio::GioFutureResult<bool>>>) {
        if let Some(result) = result.take() {
            result.resolve(true);
        }
        self.close();
    }

    pub fn set_link(&self, label: &str, url: &str) {
        self.imp().link_button().set_label(label);
        self.imp().link_button().set_uri(url);
        self.imp().link_button().set_visible(true);
    }
}

pub fn appstream(markdown: &str) -> String {
    let mut markup = String::new();
    html::push_html(
        &mut markup,
        Parser::new(markdown).filter_map(|event| match event {
            Event::Code(_)
            | Event::End(TagEnd::Emphasis | TagEnd::Item | TagEnd::List(_) | TagEnd::Paragraph)
            | Event::Start(Tag::Emphasis | Tag::Item | Tag::Paragraph)
            | Event::Text(_) => Some(event),
            Event::End(TagEnd::Heading(_)) => Some(Event::End(TagEnd::Paragraph)),
            Event::HardBreak | Event::SoftBreak => Some(Event::Text(" ".into())),
            Event::Start(Tag::Heading { .. }) => Some(Event::Start(Tag::Paragraph)),
            Event::Start(Tag::List(start)) => Some(Event::Start(Tag::List(start.map(|_| 1)))),
            Event::DisplayMath(_)
            | Event::End(_)
            | Event::FootnoteReference(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::InlineMath(_)
            | Event::Rule
            | Event::Start(_)
            | Event::TaskListMarker(_) => None,
        }),
    );
    markup
}

use adw::{
    gio,
    glib::{self, Object},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::translation;
use pulldown_cmark::{Event, Parser, Tag, TagEnd, html};
use std::{cell::Cell, rc::Rc};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbMarkdownDialog {
        button: gtk::Button,
        label: gtk::Label,
        link_button: gtk::LinkButton,
        status_page: adw::StatusPage,
    }

    impl PrbMarkdownDialog {
        pub fn button(&self) -> &gtk::Button {
            &self.button
        }

        pub fn label(&self) -> &gtk::Label {
            &self.label
        }

        pub fn link_button(&self) -> &gtk::LinkButton {
            &self.link_button
        }

        pub fn status_page(&self) -> &adw::StatusPage {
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
            let header_bar = adw::HeaderBar::new();
            header_bar.set_show_end_title_buttons(false);
            header_bar.set_show_start_title_buttons(false);
            header_bar.set_show_title(false);
            let cancel_button = gtk::Button::with_label(&translation::_g("Cancel"));
            cancel_button.connect_clicked(glib::clone!(
                #[weak(rename_to = this)]
                self.obj(),
                move |_| {
                    this.close();
                }
            ));
            header_bar.pack_start(&cancel_button);
            self.label.set_wrap(true);
            self.label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            self.label.set_xalign(0.0);
            let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
            content.append(&self.label);
            self.link_button.set_halign(gtk::Align::Start);
            content.append(&self.link_button);
            self.status_page.set_child(Some(&content));
            self.status_page.add_css_class("compact");
            self.button.add_css_class("suggested-action");
            header_bar.pack_end(&self.button);
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&header_bar);
            toolbar_view.set_content(Some(&self.status_page));
            self.obj().set_child(Some(&toolbar_view));
            self.obj().set_focus(Some(&cancel_button));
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
        link_label: &str,
        link_url: &str,
        button_label: &str,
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
                    markup += &format!("<tt>{}</tt>", glib::markup_escape_text(&text));
                }
                Event::End(TagEnd::CodeBlock) => markup += "\n",
                Event::End(TagEnd::Emphasis) => markup += "</i>",
                Event::End(TagEnd::Heading(_)) => markup += "</b>\n\n",
                Event::End(TagEnd::Item) => markup += "\n",
                Event::End(TagEnd::List(_)) => markup += "\n",
                Event::End(TagEnd::Paragraph) => markup += "\n\n",
                Event::End(TagEnd::Strong) => markup += "</b>",
                Event::HardBreak | Event::SoftBreak => markup += " ",
                Event::Start(Tag::Emphasis) => markup += "<i>",
                Event::Start(Tag::Heading { .. } | Tag::Strong) => markup += "<b>",
                Event::Start(Tag::Item) => markup += "• ",
                Event::Start(Tag::List(_)) => {
                    if !markup.is_empty() && !markup.ends_with('\n') {
                        markup += "\n";
                    }
                }
                Event::Text(text) => markup += &glib::markup_escape_text(&text),
                _ => {}
            }
        }
        this.imp().label().set_markup(markup.trim_end());
        this.imp().link_button().set_label(link_label);
        this.imp().link_button().set_uri(link_url);
        this.imp().button().set_label(button_label);
        this
    }

    pub async fn choose(&self, parent: &impl IsA<gtk::Widget>) -> bool {
        let response = gio::GioFuture::new(self, |this, _, result| {
            let result = Rc::new(Cell::new(Some(result)));
            this.imp().button().connect_clicked(glib::clone!(
                #[weak]
                this,
                #[strong]
                result,
                move |_| {
                    if let Some(result) = result.take() {
                        result.resolve(true);
                    }
                    this.close();
                }
            ));
            this.connect_closed(move |_| {
                if let Some(result) = result.take() {
                    result.resolve(false);
                }
            });
        });
        self.present(Some(parent));
        response.await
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
            _ => None,
        }),
    );
    markup
}

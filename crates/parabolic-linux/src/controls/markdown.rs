use adw::{
    glib::{self, Object},
    prelude::*,
    subclass::prelude::*,
};
use pulldown_cmark::{Event, Parser, Tag, TagEnd, html};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbMarkdownDialog {
        button: gtk::Button,
        content: gtk::Box,
        label: gtk::Label,
        status_page: adw::StatusPage,
    }

    impl PrbMarkdownDialog {
        pub fn button(&self) -> &gtk::Button {
            &self.button
        }

        pub fn content(&self) -> &gtk::Box {
            &self.content
        }

        pub fn label(&self) -> &gtk::Label {
            &self.label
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
            header_bar.set_show_title(false);
            self.content.set_orientation(gtk::Orientation::Vertical);
            self.content.set_spacing(12);
            self.label.set_wrap(true);
            self.label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            self.label.set_xalign(0.0);
            self.content.append(&self.label);
            self.status_page.set_child(Some(&self.content));
            self.status_page.add_css_class("compact");
            self.button.set_halign(gtk::Align::Center);
            self.button.add_css_class("pill");
            self.button.add_css_class("suggested-action");
            self.button.set_margin_bottom(12);
            self.button.set_margin_top(12);
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&header_bar);
            toolbar_view.set_content(Some(&self.status_page));
            toolbar_view.add_bottom_bar(&self.button);
            self.obj().set_child(Some(&toolbar_view));
            self.obj().set_default_widget(Some(&self.button));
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
        this.imp().button().set_label(button_label);
        this
    }

    pub fn add_link(&self, url: &str, label: &str) {
        self.imp()
            .content()
            .append(&gtk::LinkButton::with_label(url, label));
    }

    pub async fn choose(&self, parent: &impl IsA<gtk::Widget>) -> bool {
        let (sender, receiver) = async_channel::bounded(1);
        let button_sender = sender.clone();
        self.imp().button().connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                let _ = button_sender.try_send(true);
                this.close();
            }
        ));
        self.connect_closed(move |_| {
            let _ = sender.try_send(false);
        });
        self.present(Some(parent));
        receiver.recv().await.unwrap_or_default()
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

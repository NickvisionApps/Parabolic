use objc2::rc::Retained;
use objc2_app_kit::{
    NSColor, NSFont, NSGridCell, NSGridCellPlacement, NSGridRowAlignment, NSGridView, NSStackView,
    NSTextField, NSView,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSEdgeInsets, NSString};

#[derive(Debug)]
pub struct SettingsDialogControllerRow<'a> {
    control: &'a NSView,
    indented: bool,
    label: Option<&'a NSTextField>,
    subtitle: Option<String>,
}

impl<'a> SettingsDialogControllerRow<'a> {
    pub fn new(
        control: &'a NSView,
        label: Option<&'a NSTextField>,
        subtitle: Option<String>,
    ) -> Self {
        Self {
            control,
            indented: false,
            label,
            subtitle,
        }
    }

    pub fn new_indented(control: &'a NSView, subtitle: Option<String>) -> Self {
        Self {
            control,
            indented: true,
            label: None,
            subtitle,
        }
    }

    pub fn control(&self) -> &'a NSView {
        self.control
    }

    pub fn indented(&self) -> bool {
        self.indented
    }

    pub fn label(&self) -> Option<&'a NSTextField> {
        self.label
    }

    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }
}

pub fn settings_view(
    rows: &[SettingsDialogControllerRow],
    footer: Option<&NSView>,
    mtm: MainThreadMarker,
) -> Retained<NSView> {
    let view = if rows.is_empty() {
        NSView::new(mtm)
    } else {
        let mut grid_rows = Vec::new();
        let mut padded_rows = Vec::new();
        for row in rows {
            if !grid_rows.is_empty() {
                padded_rows.push(grid_rows.len() as isize);
            }
            match row.label() {
                Some(label) => {
                    grid_rows.push(NSArray::from_slice(&[label as &NSView, row.control()]))
                }
                None => {
                    if row.indented() {
                        let control_view = NSStackView::stackViewWithViews(
                            &NSArray::from_slice(&[row.control()]),
                            mtm,
                        );
                        control_view.setEdgeInsets(NSEdgeInsets {
                            bottom: 0.0,
                            left: 22.0,
                            right: 0.0,
                            top: 0.0,
                        });
                        grid_rows.push(NSArray::from_slice(&[
                            &*NSGridCell::emptyContentView(mtm),
                            &*control_view,
                        ]))
                    } else {
                        grid_rows.push(NSArray::from_slice(&[
                            &*NSGridCell::emptyContentView(mtm),
                            row.control(),
                        ]))
                    }
                }
            }
            if let Some(subtitle) = row.subtitle() {
                let indent = if row.indented() {
                    44.0
                } else if row.label().is_none() {
                    22.0
                } else {
                    0.0
                };
                let label =
                    NSTextField::wrappingLabelWithString(&NSString::from_str(subtitle), mtm);
                label.setFont(Some(&NSFont::systemFontOfSize(
                    NSFont::smallSystemFontSize(),
                )));
                label.setPreferredMaxLayoutWidth(250.0 - indent);
                label.setSelectable(false);
                label.setTextColor(Some(&NSColor::secondaryLabelColor()));
                label.setTranslatesAutoresizingMaskIntoConstraints(false);
                let subtitle_view = NSView::new(mtm);
                subtitle_view.addSubview(&label);
                label
                    .bottomAnchor()
                    .constraintEqualToAnchor(&subtitle_view.bottomAnchor())
                    .setActive(true);
                label
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&subtitle_view.leadingAnchor(), indent)
                    .setActive(true);
                label
                    .topAnchor()
                    .constraintEqualToAnchor(&subtitle_view.topAnchor())
                    .setActive(true);
                label
                    .trailingAnchor()
                    .constraintEqualToAnchor(&subtitle_view.trailingAnchor())
                    .setActive(true);
                label
                    .widthAnchor()
                    .constraintEqualToConstant(250.0 - indent)
                    .setActive(true);
                grid_rows.push(NSArray::from_slice(&[
                    &*NSGridCell::emptyContentView(mtm),
                    &*subtitle_view,
                ]));
            }
        }
        let grid_view =
            NSGridView::gridViewWithViews(&NSArray::from_retained_slice(&grid_rows), mtm);
        grid_view
            .columnAtIndex(0)
            .setXPlacement(NSGridCellPlacement::Trailing);
        grid_view.setRowAlignment(NSGridRowAlignment::FirstBaseline);
        grid_view.setRowSpacing(4.0);
        for index in padded_rows {
            grid_view.rowAtIndex(index).setTopPadding(6.0);
        }
        Retained::into_super(grid_view)
    };
    let root_view = NSView::new(mtm);
    view.setTranslatesAutoresizingMaskIntoConstraints(false);
    root_view.addSubview(&view);
    view.centerXAnchor()
        .constraintEqualToAnchor(&root_view.centerXAnchor())
        .setActive(true);
    view.topAnchor()
        .constraintEqualToAnchor_constant(&root_view.topAnchor(), 20.0)
        .setActive(true);
    view.bottomAnchor()
        .constraintLessThanOrEqualToAnchor_constant(&root_view.bottomAnchor(), -20.0)
        .setActive(true);
    if let Some(footer) = footer {
        footer.setTranslatesAutoresizingMaskIntoConstraints(false);
        root_view.addSubview(footer);
        footer
            .leadingAnchor()
            .constraintEqualToAnchor_constant(&root_view.leadingAnchor(), 20.0)
            .setActive(true);
        footer
            .topAnchor()
            .constraintGreaterThanOrEqualToAnchor_constant(&view.bottomAnchor(), 12.0)
            .setActive(true);
        footer
            .bottomAnchor()
            .constraintEqualToAnchor_constant(&root_view.bottomAnchor(), -20.0)
            .setActive(true);
    }
    root_view
}

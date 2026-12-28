use objc2::rc::Retained;
use objc2_app_kit::{
    NSColor, NSFont, NSGridCell, NSGridCellPlacement, NSGridRowAlignment, NSGridView, NSTextField,
    NSView,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSString};

#[derive(Debug)]
pub struct SettingsDialogControllerRow<'a> {
    control: &'a NSView,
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
            label,
            subtitle,
        }
    }

    pub fn control(&self) -> &'a NSView {
        self.control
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
                None => grid_rows.push(NSArray::from_slice(&[
                    &*NSGridCell::emptyContentView(mtm),
                    row.control(),
                ])),
            }
            if let Some(subtitle) = row.subtitle() {
                let indent = if row.label().is_none() { 22.0 } else { 0.0 };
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
    root_view
}

//! Gallery sections, one module per component family.
//!
//! Every section exposes `pub fn section(window, cx) -> impl IntoElement` with the
//! component demo; the gallery adds the section header. Sections may create their own
//! state entities with `window.use_keyed_state` keyed on a unique id.

use gpui::{AnyElement, App, IntoElement as _, Window};

pub struct SectionInfo {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyElement,
}

pub fn all() -> Vec<SectionInfo> {
    vec![
        SectionInfo {
            id: "overview",
            group: "Foundations",
            title: "Overview",
            description: "The library, the theme modes and the porting process.",
            build: |window, cx| overview::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "typography",
            group: "Foundations",
            title: "Typography",
            description: "The text variant scale of Gravity UI.",
            build: |window, cx| typography::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "colors",
            group: "Foundations",
            title: "Colors",
            description: "The generated Gravity colour tokens.",
            build: |window, cx| colors::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "icons",
            group: "Foundations",
            title: "Icons",
            description: "The complete @gravity-ui/icons set.",
            build: |window, cx| icons::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "button",
            group: "Inputs",
            title: "Button",
            description: "22 views, 5 sizes, 14 pins, states and icons.",
            build: |window, cx| button::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "checkbox",
            group: "Inputs",
            title: "Checkbox",
            description: "Gravity UI checkbox component.",
            build: |window, cx| checkbox::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "radio",
            group: "Inputs",
            title: "Radio",
            description: "Gravity UI radio component.",
            build: |window, cx| radio::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "radio_group",
            group: "Inputs",
            title: "Radio Group",
            description: "Gravity UI radio group component.",
            build: |window, cx| radio_group::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "segmented_radio_group",
            group: "Inputs",
            title: "Segmented Radio Group",
            description: "Gravity UI segmented radio group component.",
            build: |window, cx| segmented_radio_group::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "switch",
            group: "Inputs",
            title: "Switch",
            description: "Gravity UI switch component.",
            build: |window, cx| switch::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "text_input",
            group: "Inputs",
            title: "Text Input",
            description: "Gravity UI text input component.",
            build: |window, cx| text_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "number_input",
            group: "Inputs",
            title: "Number Input",
            description: "Gravity UI number input component.",
            build: |window, cx| number_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "pin_input",
            group: "Inputs",
            title: "Pin Input",
            description: "Gravity UI pin input component.",
            build: |window, cx| pin_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "slider",
            group: "Inputs",
            title: "Slider",
            description: "Gravity UI slider component.",
            build: |window, cx| slider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "select",
            group: "Inputs",
            title: "Select",
            description: "Gravity UI select component.",
            build: |window, cx| select::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "clipboard_button",
            group: "Inputs",
            title: "Clipboard Button",
            description: "Gravity UI clipboard button component.",
            build: |window, cx| clipboard_button::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "file_preview",
            group: "Inputs",
            title: "File Preview",
            description: "Gravity UI file preview card with actions.",
            build: |window, cx| file_preview::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "file_drop_zone",
            group: "Inputs",
            title: "File Drop Zone",
            description: "Gravity UI file drop zone component.",
            build: |window, cx| file_drop_zone::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "avatar",
            group: "Data display",
            title: "Avatar",
            description: "Gravity UI avatar component.",
            build: |window, cx| avatar::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "avatar_stack",
            group: "Data display",
            title: "Avatar Stack",
            description: "Gravity UI avatar stack component.",
            build: |window, cx| avatar_stack::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user",
            group: "Data display",
            title: "User",
            description: "Gravity UI user component.",
            build: |window, cx| user::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user_label",
            group: "Data display",
            title: "User Label",
            description: "Gravity UI user label component.",
            build: |window, cx| user_label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "card",
            group: "Data display",
            title: "Card",
            description: "Gravity UI card component.",
            build: |window, cx| card::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "definition_list",
            group: "Data display",
            title: "Definition List",
            description: "Gravity UI definition list component.",
            build: |window, cx| definition_list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "label",
            group: "Data display",
            title: "Label",
            description: "Gravity UI label component.",
            build: |window, cx| label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "list",
            group: "Data display",
            title: "List",
            description: "Gravity UI list component.",
            build: |window, cx| list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "table",
            group: "Data display",
            title: "Table",
            description: "Gravity UI table component.",
            build: |window, cx| table::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toc",
            group: "Data display",
            title: "Toc",
            description: "Gravity UI toc component.",
            build: |window, cx| toc::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "alert",
            group: "Feedback",
            title: "Alert",
            description: "Gravity UI alert component.",
            build: |window, cx| alert::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "progress",
            group: "Feedback",
            title: "Progress",
            description: "Gravity UI progress component.",
            build: |window, cx| progress::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "spin",
            group: "Feedback",
            title: "Spin",
            description: "Gravity UI spin component.",
            build: |window, cx| spin::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "loader",
            group: "Feedback",
            title: "Loader",
            description: "Gravity UI loader component.",
            build: |window, cx| loader::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "skeleton",
            group: "Feedback",
            title: "Skeleton",
            description: "Gravity UI skeleton component.",
            build: |window, cx| skeleton::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "placeholder_container",
            group: "Feedback",
            title: "Placeholder Container",
            description: "Gravity UI placeholder container component.",
            build: |window, cx| placeholder_container::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "breadcrumbs",
            group: "Navigation",
            title: "Breadcrumbs",
            description: "Gravity UI breadcrumbs component.",
            build: |window, cx| breadcrumbs::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "pagination",
            group: "Navigation",
            title: "Pagination",
            description: "Gravity UI pagination component.",
            build: |window, cx| pagination::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "tabs",
            group: "Navigation",
            title: "Tabs",
            description: "Gravity UI tabs component.",
            build: |window, cx| tabs::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "accordion",
            group: "Navigation",
            title: "Accordion",
            description: "Gravity UI accordion component.",
            build: |window, cx| accordion::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "disclosure",
            group: "Navigation",
            title: "Disclosure",
            description: "Gravity UI disclosure component.",
            build: |window, cx| disclosure::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "stepper",
            group: "Navigation",
            title: "Stepper",
            description: "Gravity UI stepper component.",
            build: |window, cx| stepper::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "menu",
            group: "Navigation",
            title: "Menu",
            description: "Gravity UI menu component.",
            build: |window, cx| menu::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "modal",
            group: "Overlays",
            title: "Modal",
            description: "Gravity UI modal component.",
            build: |window, cx| modal::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "dialog",
            group: "Overlays",
            title: "Dialog",
            description: "Gravity UI dialog component.",
            build: |window, cx| dialog::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "drawer",
            group: "Overlays",
            title: "Drawer",
            description: "Gravity UI drawer component.",
            build: |window, cx| drawer::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "sheet",
            group: "Overlays",
            title: "Sheet",
            description: "Gravity UI sheet component.",
            build: |window, cx| sheet::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "popup",
            group: "Overlays",
            title: "Popup",
            description: "Gravity UI popup component.",
            build: |window, cx| popup::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "popover",
            group: "Overlays",
            title: "Popover",
            description: "Gravity UI popover component.",
            build: |window, cx| popover::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "tooltip",
            group: "Overlays",
            title: "Tooltip",
            description: "Gravity UI tooltip component.",
            build: |window, cx| tooltip::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toaster",
            group: "Overlays",
            title: "Toaster",
            description: "Gravity UI toaster component.",
            build: |window, cx| toaster::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "overlay",
            group: "Overlays",
            title: "Overlay",
            description: "Gravity UI overlay component.",
            build: |window, cx| overlay::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "actions_panel",
            group: "Overlays",
            title: "Actions Panel",
            description: "Gravity UI actions panel component.",
            build: |window, cx| actions_panel::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "help_mark",
            group: "Utilities",
            title: "Help Mark",
            description: "Gravity UI help mark component.",
            build: |window, cx| help_mark::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "hotkey",
            group: "Utilities",
            title: "Hotkey",
            description: "Gravity UI hotkey component.",
            build: |window, cx| hotkey::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "arrow_toggle",
            group: "Utilities",
            title: "Arrow Toggle",
            description: "Gravity UI arrow toggle component.",
            build: |window, cx| arrow_toggle::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "color_picker",
            group: "Utilities",
            title: "Color Picker",
            description: "Gravity UI color picker component.",
            build: |window, cx| color_picker::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "palette",
            group: "Utilities",
            title: "Palette",
            description: "Gravity UI palette component.",
            build: |window, cx| palette::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "copy_to_clipboard",
            group: "Utilities",
            title: "Copy To Clipboard",
            description: "Gravity UI copy to clipboard component.",
            build: |window, cx| copy_to_clipboard::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "control_label",
            group: "Utilities",
            title: "Control Label",
            description: "Gravity UI control label component.",
            build: |window, cx| control_label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "link",
            group: "Utilities",
            title: "Link",
            description: "Gravity UI link component.",
            build: |window, cx| link::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "divider",
            group: "Utilities",
            title: "Divider",
            description: "Gravity UI divider component.",
            build: |window, cx| divider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "layout",
            group: "Utilities",
            title: "Layout",
            description: "Gravity UI layout component.",
            build: |window, cx| layout::section(window, cx).into_any_element(),
        },
    ]
}

pub mod accordion;
pub mod actions_panel;
pub mod alert;
pub mod arrow_toggle;
pub mod avatar;
pub mod avatar_stack;
pub mod breadcrumbs;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod clipboard_button;
pub mod color_picker;
pub mod colors;
pub mod control_label;
pub mod copy_to_clipboard;
pub mod definition_list;
pub mod dialog;
pub mod disclosure;
pub mod divider;
pub mod drawer;
pub mod file_drop_zone;
pub mod file_preview;
pub mod help_mark;
pub mod hotkey;
pub mod icons;
pub mod label;
pub mod layout;
pub mod link;
pub mod list;
pub mod loader;
pub mod menu;
pub mod modal;
pub mod number_input;
pub mod overlay;
pub mod overview;
pub mod pagination;
pub mod palette;
pub mod pin_input;
pub mod placeholder_container;
pub mod popover;
pub mod popup;
pub mod progress;
pub mod radio;
pub mod radio_group;
pub mod segmented_radio_group;
pub mod select;
pub mod sheet;
pub mod skeleton;
pub mod slider;
pub mod spin;
pub mod stepper;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text_input;
pub mod toaster;
pub mod toc;
pub mod tooltip;
pub mod typography;
pub mod user;
pub mod user_label;

//! Gallery sections, one module per component family.
//!
//! Every section exposes `pub fn section(window, cx) -> impl IntoElement` with the
//! component demo; the gallery adds the section header. Sections may create their own
//! state entities with `window.use_keyed_state` keyed on a unique id.

use gpui::{AnyElement, App, IntoElement as _, Window};

pub struct SectionInfo {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyElement,
}

pub fn all() -> Vec<SectionInfo> {
    vec![
        SectionInfo {
            id: "overview",
            title: "Overview",
            description: "The library, the theme modes and the porting process.",
            build: |window, cx| overview::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "typography",
            title: "Typography",
            description: "The text variant scale of Gravity UI.",
            build: |window, cx| typography::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "colors",
            title: "Colors",
            description: "The generated Gravity colour tokens.",
            build: |window, cx| colors::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "icons",
            title: "Icons",
            description: "The complete @gravity-ui/icons set.",
            build: |window, cx| icons::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "button",
            title: "Button",
            description: "22 views, 5 sizes, 14 pins, states and icons.",
            build: |window, cx| button::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "accordion",
            title: "Accordion",
            description: "Gravity UI component.",
            build: |window, cx| accordion::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "actions_panel",
            title: "Actions Panel",
            description: "Gravity UI component.",
            build: |window, cx| actions_panel::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "alert",
            title: "Alert",
            description: "Gravity UI component.",
            build: |window, cx| alert::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "arrow_toggle",
            title: "Arrow Toggle",
            description: "Gravity UI component.",
            build: |window, cx| arrow_toggle::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "avatar",
            title: "Avatar",
            description: "Gravity UI component.",
            build: |window, cx| avatar::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "avatar_stack",
            title: "Avatar Stack",
            description: "Gravity UI component.",
            build: |window, cx| avatar_stack::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "breadcrumbs",
            title: "Breadcrumbs",
            description: "Gravity UI component.",
            build: |window, cx| breadcrumbs::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "card",
            title: "Card",
            description: "Gravity UI component.",
            build: |window, cx| card::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "checkbox",
            title: "Checkbox",
            description: "Gravity UI component.",
            build: |window, cx| checkbox::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "clipboard_button",
            title: "Clipboard Button",
            description: "Gravity UI component.",
            build: |window, cx| clipboard_button::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "color_picker",
            title: "Color Picker",
            description: "Gravity UI component.",
            build: |window, cx| color_picker::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "control_label",
            title: "Control Label",
            description: "Gravity UI component.",
            build: |window, cx| control_label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "copy_to_clipboard",
            title: "Copy To Clipboard",
            description: "Gravity UI component.",
            build: |window, cx| copy_to_clipboard::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "definition_list",
            title: "Definition List",
            description: "Gravity UI component.",
            build: |window, cx| definition_list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "dialog",
            title: "Dialog",
            description: "Gravity UI component.",
            build: |window, cx| dialog::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "disclosure",
            title: "Disclosure",
            description: "Gravity UI component.",
            build: |window, cx| disclosure::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "divider",
            title: "Divider",
            description: "Gravity UI component.",
            build: |window, cx| divider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "drawer",
            title: "Drawer",
            description: "Gravity UI component.",
            build: |window, cx| drawer::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "file_drop_zone",
            title: "File Drop Zone",
            description: "Gravity UI component.",
            build: |window, cx| file_drop_zone::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "help_mark",
            title: "Help Mark",
            description: "Gravity UI component.",
            build: |window, cx| help_mark::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "hotkey",
            title: "Hotkey",
            description: "Gravity UI component.",
            build: |window, cx| hotkey::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "label",
            title: "Label",
            description: "Gravity UI component.",
            build: |window, cx| label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "layout",
            title: "Layout",
            description: "Gravity UI component.",
            build: |window, cx| layout::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "link",
            title: "Link",
            description: "Gravity UI component.",
            build: |window, cx| link::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "list",
            title: "List",
            description: "Gravity UI component.",
            build: |window, cx| list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "loader",
            title: "Loader",
            description: "Gravity UI component.",
            build: |window, cx| loader::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "menu",
            title: "Menu",
            description: "Gravity UI component.",
            build: |window, cx| menu::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "modal",
            title: "Modal",
            description: "Gravity UI component.",
            build: |window, cx| modal::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "number_input",
            title: "Number Input",
            description: "Gravity UI component.",
            build: |window, cx| number_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "overlay",
            title: "Overlay",
            description: "Gravity UI component.",
            build: |window, cx| overlay::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "pagination",
            title: "Pagination",
            description: "Gravity UI component.",
            build: |window, cx| pagination::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "palette",
            title: "Palette",
            description: "Gravity UI component.",
            build: |window, cx| palette::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "pin_input",
            title: "Pin Input",
            description: "Gravity UI component.",
            build: |window, cx| pin_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "placeholder_container",
            title: "Placeholder Container",
            description: "Gravity UI component.",
            build: |window, cx| placeholder_container::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "popover",
            title: "Popover",
            description: "Gravity UI component.",
            build: |window, cx| popover::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "popup",
            title: "Popup",
            description: "Gravity UI component.",
            build: |window, cx| popup::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "progress",
            title: "Progress",
            description: "Gravity UI component.",
            build: |window, cx| progress::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "radio",
            title: "Radio",
            description: "Gravity UI component.",
            build: |window, cx| radio::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "radio_group",
            title: "Radio Group",
            description: "Gravity UI component.",
            build: |window, cx| radio_group::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "segmented_radio_group",
            title: "Segmented Radio Group",
            description: "Gravity UI component.",
            build: |window, cx| segmented_radio_group::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "select",
            title: "Select",
            description: "Gravity UI component.",
            build: |window, cx| select::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "sheet",
            title: "Sheet",
            description: "Gravity UI component.",
            build: |window, cx| sheet::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "skeleton",
            title: "Skeleton",
            description: "Gravity UI component.",
            build: |window, cx| skeleton::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "slider",
            title: "Slider",
            description: "Gravity UI component.",
            build: |window, cx| slider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "spin",
            title: "Spin",
            description: "Gravity UI component.",
            build: |window, cx| spin::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "stepper",
            title: "Stepper",
            description: "Gravity UI component.",
            build: |window, cx| stepper::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "switch",
            title: "Switch",
            description: "Gravity UI component.",
            build: |window, cx| switch::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "table",
            title: "Table",
            description: "Gravity UI component.",
            build: |window, cx| table::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "tabs",
            title: "Tabs",
            description: "Gravity UI component.",
            build: |window, cx| tabs::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "text_input",
            title: "Text Input",
            description: "Gravity UI component.",
            build: |window, cx| text_input::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toaster",
            title: "Toaster",
            description: "Gravity UI component.",
            build: |window, cx| toaster::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toc",
            title: "Toc",
            description: "Gravity UI component.",
            build: |window, cx| toc::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "tooltip",
            title: "Tooltip",
            description: "Gravity UI component.",
            build: |window, cx| tooltip::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user",
            title: "User",
            description: "Gravity UI component.",
            build: |window, cx| user::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user_label",
            title: "User Label",
            description: "Gravity UI component.",
            build: |window, cx| user_label::section(window, cx).into_any_element(),
        },
    ]
}

pub mod overview;
pub mod typography;
pub mod colors;
pub mod icons;
pub mod button;
pub mod accordion;
pub mod actions_panel;
pub mod alert;
pub mod arrow_toggle;
pub mod avatar;
pub mod avatar_stack;
pub mod breadcrumbs;
pub mod card;
pub mod checkbox;
pub mod clipboard_button;
pub mod color_picker;
pub mod control_label;
pub mod copy_to_clipboard;
pub mod definition_list;
pub mod dialog;
pub mod disclosure;
pub mod divider;
pub mod drawer;
pub mod file_drop_zone;
pub mod help_mark;
pub mod hotkey;
pub mod label;
pub mod layout;
pub mod link;
pub mod list;
pub mod loader;
pub mod menu;
pub mod modal;
pub mod number_input;
pub mod overlay;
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
pub mod user;
pub mod user_label;

//! Gallery sections, one module per component family.
//!
//! Every section exposes `pub fn section(window, cx) -> impl IntoElement` with the
//! component demo; the gallery adds the section header. Sections may create their own
//! state entities with `window.use_keyed_state` keyed on a unique id.

use std::hash::{BuildHasher, RandomState};

use gpui::{AnyElement, App, IntoElement, Styled, Window, prelude::*};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;

#[derive(Clone, Copy)]
pub struct SectionInfo {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub build: fn(&mut Window, &mut App) -> AnyElement,
}

#[derive(Clone, Copy)]
pub struct ExampleInfo {
    pub id: &'static str,
    pub title: &'static str,
}

fn initial_brand_seed() -> u32 {
    std::env::var("GRAVITY_GALLERY_BRAND_SEED")
        .ok()
        .and_then(|value| {
            let hex = value.strip_prefix('#').unwrap_or(&value);
            (hex.len() == 6)
                .then(|| u32::from_str_radix(hex, 16).ok())
                .flatten()
        })
        .unwrap_or_else(|| RandomState::new().hash_one(()) as u32 & 0xffffff)
}

const LIST_EXAMPLE_COUNT: usize = list_stories::EXAMPLES.len() + list_drag_stories::EXAMPLES.len();

const LIST_EXAMPLES: [ExampleInfo; LIST_EXAMPLE_COUNT] = {
    let mut examples = [list_stories::EXAMPLES[0]; LIST_EXAMPLE_COUNT];
    let mut index = 0;
    while index < LIST_EXAMPLE_COUNT {
        examples[index] = if index < list_stories::EXAMPLES.len() {
            list_stories::EXAMPLES[index]
        } else {
            list_drag_stories::EXAMPLES[index - list_stories::EXAMPLES.len()]
        };
        index += 1;
    }
    examples
};

impl SectionInfo {
    pub fn group_path(&self) -> String {
        match self.group {
            crate::FOUNDATIONS | "Branding" | "Hooks" | "Lab" | "Legacy" => self.group.into(),
            group => format!("Components / {group}"),
        }
    }

    pub fn examples(&self) -> &'static [ExampleInfo] {
        examples(self.id)
    }
}

pub fn example_group(section: &str, example: &str) -> Option<&'static str> {
    (section == "list"
        && matches!(
            example,
            "pragmatic-drag-and-drop"
                | "pragmatic-drag-and-drop-virtualized"
                | "dnd-kit"
                | "dnd-kit-virtualized"
        ))
    .then_some("Drag and drop integrations")
}

pub fn examples(section: &str) -> &'static [ExampleInfo] {
    match section {
        "action_tooltip" => action_tooltip::EXAMPLES,
        "accordion" => accordion::EXAMPLES,
        "actions_panel" => actions_panel::EXAMPLES,
        "alert" => alert::EXAMPLES,
        "arrow_toggle" => arrow_toggle::EXAMPLES,
        "async_action" => async_action::EXAMPLES,
        "avatar" => avatar::EXAMPLES,
        "avatar_stack" => avatar_stack::EXAMPLES,
        "branding_example" => branding_example::EXAMPLES,
        "branding_palette" => branding_palette::EXAMPLES,
        "breadcrumbs" => breadcrumbs::EXAMPLES,
        "button" => button::EXAMPLES,
        "card" => card::EXAMPLES,
        "checkbox" => checkbox::EXAMPLES,
        "clipboard_button" => clipboard_button::EXAMPLES,
        "clipboard_icon" => clipboard_icon::EXAMPLES,
        "collapse_children" => collapse_children::EXAMPLES,
        "color_generator" => color_generator::EXAMPLES,
        "color_picker" => color_picker::EXAMPLES,
        "colors" => colors::EXAMPLES,
        "definition_list" => definition_list::EXAMPLES,
        "disclosure" => disclosure::EXAMPLES,
        "divider" => divider::EXAMPLES,
        "dialog" => dialog::EXAMPLES,
        "drawer" => drawer::EXAMPLES,
        "drop_zone" => file_hooks::DROP_EXAMPLES,
        "file_drop_zone" => file_drop_zone::EXAMPLES,
        "file_input" => file_hooks::INPUT_EXAMPLES,
        "file_preview" => file_preview::EXAMPLES,
        "help_mark" => help_mark::EXAMPLES,
        "hotkey" => hotkey::EXAMPLES,
        "icon" => icons::EXAMPLES,
        "label" => label::EXAMPLES,
        "link" => link::EXAMPLES,
        "list" => &LIST_EXAMPLES,
        "list_item_view" => list_item_view::EXAMPLES,
        "loader" => loader::EXAMPLES,
        "menu" => menu::EXAMPLES,
        "modal" => modal::EXAMPLES,
        "number_input" => number_input::EXAMPLES,
        "overlay" => overlay::EXAMPLES,
        "pagination" => pagination::EXAMPLES,
        "palette" => palette::EXAMPLES,
        "password_input" => text_entry_stories::PASSWORD_EXAMPLES,
        "placeholder_container" => placeholder_container::EXAMPLES,
        "pin_input" => pin_input::EXAMPLES,
        "popover" => popover::EXAMPLES,
        "portal" => portal::EXAMPLES,
        "popup" => popup::EXAMPLES,
        "progress" => progress::EXAMPLES,
        "radio" => radio::EXAMPLES,
        "radio_group" => radio_group::EXAMPLES,
        "segmented_radio_group" => segmented_radio_group::EXAMPLES,
        "select" => select::EXAMPLES,
        "sheet" => sheet::EXAMPLES,
        "skeleton" => skeleton::EXAMPLES,
        "slider" => slider::EXAMPLES,
        "spin" => spin::EXAMPLES,
        "stepper" => stepper::EXAMPLES,
        "suggest" => suggest::EXAMPLES,
        "switch" => switch::EXAMPLES,
        "tabs" => tabs::EXAMPLES,
        "text" => text::EXAMPLES,
        "theme_provider" => theme_provider::EXAMPLES,
        "text_area" => text_entry_stories::TEXT_AREA_EXAMPLES,
        "text_input" => text_entry_stories::TEXT_INPUT_EXAMPLES,
        "toaster" => toaster::EXAMPLES,
        "toc" => toc::EXAMPLES,
        "tooltip" => tooltip::EXAMPLES,
        "typography" => typography::EXAMPLES,
        "user" => user::EXAMPLES,
        "user_label" => user_label::EXAMPLES,
        "col" => layout_stories::COL_EXAMPLES,
        "container" => layout_stories::CONTAINER_EXAMPLES,
        "flex" => layout_stories::FLEX_EXAMPLES,
        "row" => layout_stories::ROW_EXAMPLES,
        "legacy_menu" => legacy_menu::MENU_EXAMPLES,
        "legacy_list" => legacy_list::LIST_EXAMPLES,
        "legacy_list_item" => legacy_list::ITEM_EXAMPLES,
        "dropdown_menu" => legacy_menu::DROPDOWN_EXAMPLES,
        "table" => table::EXAMPLES,
        "table_column_setup" => table_column_setup::EXAMPLES,
        _ => &[],
    }
}

pub fn example_is_centered(section: &str, example: &str) -> bool {
    match section {
        "action_tooltip" | "dialog" | "menu" | "modal" | "popover" | "tooltip" => true,
        "popup" => matches!(example, "placement" | "position"),
        "list" => true,
        "list_item_view" => example != "showcase",
        _ => false,
    }
}

pub fn example(
    section: &str,
    example: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match section {
        "action_tooltip" => action_tooltip::example(example, window, cx).into_any_element(),
        "accordion" => accordion::example(example, window, cx).into_any_element(),
        "actions_panel" => actions_panel::example(example, window, cx).into_any_element(),
        "alert" => alert::example(example, window, cx).into_any_element(),
        "arrow_toggle" => arrow_toggle::example(example, window, cx).into_any_element(),
        "async_action" => async_action::example(example, window, cx).into_any_element(),
        "avatar" => avatar::example(example, window, cx).into_any_element(),
        "avatar_stack" => avatar_stack::example(example, window, cx).into_any_element(),
        "branding_example" => branding_example::example(example, window, cx).into_any_element(),
        "branding_palette" => branding_palette::example(example, window, cx).into_any_element(),
        "breadcrumbs" => breadcrumbs::example(example, window, cx).into_any_element(),
        "button" => button::example(example, window, cx).into_any_element(),
        "card" => card::example(example, window, cx).into_any_element(),
        "checkbox" => checkbox::example(example, window, cx).into_any_element(),
        "clipboard_button" => clipboard_button::example(example, window, cx).into_any_element(),
        "clipboard_icon" => clipboard_icon::example(example, window, cx).into_any_element(),
        "collapse_children" => collapse_children::example(example, window, cx),
        "color_generator" => color_generator::example(example, window, cx).into_any_element(),
        "color_picker" => color_picker::example(example, window, cx).into_any_element(),
        "colors" => colors::example(example, window, cx).into_any_element(),
        "definition_list" => definition_list::example(example, window, cx).into_any_element(),
        "disclosure" => disclosure::example(example, window, cx).into_any_element(),
        "divider" => divider::example(example, window, cx).into_any_element(),
        "dialog" => dialog::example(example, window, cx).into_any_element(),
        "drawer" => drawer::example(example, window, cx).into_any_element(),
        "drop_zone" => file_hooks::drop_example(example, window, cx).into_any_element(),
        "file_drop_zone" => file_drop_zone::example(example, window, cx).into_any_element(),
        "file_input" => file_hooks::input_example(example, window, cx).into_any_element(),
        "file_preview" => file_preview::example(example, window, cx).into_any_element(),
        "help_mark" => help_mark::example(example, window, cx).into_any_element(),
        "hotkey" => hotkey::example(example, window, cx).into_any_element(),
        "icon" => icons::example(example, window, cx).into_any_element(),
        "label" => label::example(example, window, cx).into_any_element(),
        "link" => link::example(example, window, cx).into_any_element(),
        "list"
            if list_drag_stories::EXAMPLES
                .iter()
                .any(|item| item.id == example) =>
        {
            list_drag_stories::example(example, window, cx).into_any_element()
        }
        "list" => list_stories::example(example, window, cx).into_any_element(),
        "list_item_view" => list_item_view::example(example, window, cx).into_any_element(),
        "loader" => loader::example(example, window, cx).into_any_element(),
        "menu" => menu::example(example, window, cx).into_any_element(),
        "modal" => modal::example(example, window, cx).into_any_element(),
        "number_input" => number_input::example(example, window, cx).into_any_element(),
        "overlay" => overlay::example(example, window, cx).into_any_element(),
        "pagination" => pagination::example(example, window, cx).into_any_element(),
        "palette" => palette::example(example, window, cx).into_any_element(),
        "password_input" => {
            text_entry_stories::password_example(example, window, cx).into_any_element()
        }
        "placeholder_container" => {
            placeholder_container::example(example, window, cx).into_any_element()
        }
        "pin_input" => pin_input::example(example, window, cx).into_any_element(),
        "popover" => popover::example(example, window, cx).into_any_element(),
        "portal" => portal::example(example, window, cx).into_any_element(),
        "popup" => popup::example(example, window, cx).into_any_element(),
        "progress" => progress::example(example, window, cx).into_any_element(),
        "radio" => radio::example(example, window, cx).into_any_element(),
        "radio_group" => radio_group::example(example, window, cx).into_any_element(),
        "segmented_radio_group" => {
            segmented_radio_group::example(example, window, cx).into_any_element()
        }
        "select" => select::example(example, window, cx).into_any_element(),
        "sheet" => sheet::example(example, window, cx).into_any_element(),
        "skeleton" => skeleton::example(example, window, cx).into_any_element(),
        "slider" => slider::example(example, window, cx).into_any_element(),
        "spin" => spin::example(example, window, cx).into_any_element(),
        "stepper" => stepper::example(example, window, cx).into_any_element(),
        "suggest" => suggest::example(example, window, cx).into_any_element(),
        "switch" => switch::example(example, window, cx).into_any_element(),
        "tabs" => tabs::example(example, window, cx).into_any_element(),
        "text" => text::example(example, window, cx).into_any_element(),
        "theme_provider" => theme_provider::example(example, window, cx).into_any_element(),
        "text_area" => {
            text_entry_stories::text_area_example(example, window, cx).into_any_element()
        }
        "text_input" => {
            text_entry_stories::text_input_example(example, window, cx).into_any_element()
        }
        "toaster" => toaster::example(example, window, cx).into_any_element(),
        "toc" => toc::example(example, window, cx).into_any_element(),
        "tooltip" => tooltip::example(example, window, cx).into_any_element(),
        "typography" => typography::example(example, window, cx).into_any_element(),
        "user" => user::example(example, window, cx).into_any_element(),
        "user_label" => user_label::example(example, window, cx).into_any_element(),
        "col" => layout_stories::col(example, window, cx).into_any_element(),
        "container" => layout_stories::container(example, window, cx).into_any_element(),
        "flex" => layout_stories::flex(example, window, cx).into_any_element(),
        "row" => layout_stories::row(example, window, cx).into_any_element(),
        "legacy_menu" => legacy_menu::menu_example(example, window, cx).into_any_element(),
        "legacy_list" => legacy_list::list(example, window, cx),
        "legacy_list_item" => legacy_list::item(example, window, cx),
        "dropdown_menu" => legacy_menu::dropdown_example(example, window, cx).into_any_element(),
        "table" => table::example(example, window, cx).into_any_element(),
        "table_column_setup" => table_column_setup::example(example, window, cx).into_any_element(),
        _ => unreachable!(),
    }
}

fn indicator_story_row(rtl: bool) -> gpui::Div {
    h_flex()
        .w_full()
        .items_start()
        .flex_wrap()
        .when(rtl, |row| row.flex_row_reverse())
        .gap(spacing::X6)
}

fn indicator_story_item(
    title: impl Into<gpui::SharedString>,
    body: impl IntoElement,
    rtl: bool,
) -> gpui::Div {
    v_flex()
        .when_else(rtl, |item| item.items_end(), |item| item.items_start())
        .gap(spacing::X3)
        .child(Text::new(title).variant(TextVariant::Subheader3))
        .child(body)
}

pub fn all() -> &'static [SectionInfo] {
    static SECTIONS: &[SectionInfo] = &[
        SectionInfo {
            id: "overview",
            group: "Foundations",
            title: "Overview",
            description: "Explore Gravity UI components for desktop applications built with Rust and GPUI.",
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
            id: "branding_example",
            group: "Branding",
            title: "Example",
            description: "Preview a custom brand palette across Gravity components.",
            build: |window, cx| branding_example::example("example", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "branding_palette",
            group: "Branding",
            title: "Palette Generator",
            description: "Generate and export Gravity color scales.",
            build: |window, cx| branding_palette::example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "async_action",
            group: "Hooks",
            title: "useAsyncActionHandler",
            description: "Show loading feedback while an action is pending.",
            build: |window, cx| async_action::example("showcase", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "collapse_children",
            group: "Hooks",
            title: "useCollapseChildren",
            description: "Collapse overflowing children as the available width changes.",
            build: |window, cx| collapse_children::example("default", window, cx),
        },
        SectionInfo {
            id: "color_generator",
            group: "Hooks",
            title: "useColorGenerator",
            description: "Generate stable avatar colors and inspect their contrast.",
            build: |window, cx| color_generator::example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "drop_zone",
            group: "Hooks",
            title: "useDropZone",
            description: "Inspect files dropped on a native drop target.",
            build: |window, cx| file_hooks::drop_example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "file_input",
            group: "Hooks",
            title: "useFileInput",
            description: "Open the native chooser for one file.",
            build: |window, cx| file_hooks::input_example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "theme_provider",
            group: "Utils",
            title: "ThemeProvider",
            description: "Apply a theme to a subtree and its overlays.",
            build: |window, cx| theme_provider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "text-wrapping",
            group: "Foundations",
            title: "Typography / Word Break",
            description: "Compare word wrapping and whitespace preservation.",
            build: |window, cx| typography::wrapping_section(window, cx).into_any_element(),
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
            id: "text_area",
            group: "Inputs",
            title: "Text Area",
            description: "Gravity UI multiline text field.",
            build: |window, cx| {
                text_entry_stories::text_area_example("default", window, cx).into_any_element()
            },
        },
        SectionInfo {
            id: "password_input",
            group: "Inputs",
            title: "Password Input",
            description: "Gravity UI password field with reveal and copy.",
            build: |window, cx| {
                text_entry_stories::password_example("default", window, cx).into_any_element()
            },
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
            id: "suggest",
            group: "Lab",
            title: "Suggest",
            description: "Autocomplete with rich suggestions, custom controls, and virtualized results.",
            build: |window, cx| suggest::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "clipboard_button",
            group: "Utils",
            title: "Clipboard Button",
            description: "Gravity UI clipboard button component.",
            build: |window, cx| clipboard_button::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "clipboard_icon",
            group: "Utils",
            title: "ClipboardIcon",
            description: "Clipboard glyphs for pending, successful, and failed copies.",
            build: |window, cx| clipboard_icon::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "file_preview",
            group: "Data Display",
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
            group: "Data Display",
            title: "Avatar",
            description: "Gravity UI avatar component.",
            build: |window, cx| avatar::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "avatar_stack",
            group: "Data Display",
            title: "Avatar Stack",
            description: "Gravity UI avatar stack component.",
            build: |window, cx| avatar_stack::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user",
            group: "Data Display",
            title: "User",
            description: "Gravity UI user component.",
            build: |window, cx| user::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "user_label",
            group: "Data Display",
            title: "User Label",
            description: "Gravity UI user label component.",
            build: |window, cx| user_label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "card",
            group: "Data Display",
            title: "Card",
            description: "Gravity UI card component.",
            build: |window, cx| card::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "definition_list",
            group: "Data Display",
            title: "Definition List",
            description: "Gravity UI definition list component.",
            build: |window, cx| definition_list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "label",
            group: "Data Display",
            title: "Label",
            description: "Gravity UI label component.",
            build: |window, cx| label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "icon",
            group: "Data Display",
            title: "Icon",
            description: "Gravity icons inherit color from the surrounding text.",
            build: |window, cx| icons::example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "text",
            group: "Data Display",
            title: "Text",
            description: "Gravity typography, wrapping, and truncation.",
            build: |window, cx| text::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "list",
            group: "Data Display",
            title: "List",
            description: "Gravity UI list component.",
            build: |window, cx| list::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "list_item_view",
            group: "Data Display",
            title: "ListItemView",
            description: "Gravity list row layouts, content, and controls.",
            build: |window, cx| list_item_view::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "list_virtualizer",
            group: "Data Display",
            title: "ListVirtualizer",
            description: "Share virtualization settings across lists and select menus.",
            build: |window, cx| list_virtualizer::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "scroll_container",
            group: "Utils",
            title: "Scroll Container",
            description: "Scrollable viewports with overlay scrollbars and nested scrolling.",
            build: |window, cx| scroll_container::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "virtualizer",
            group: "Data Display",
            title: "Virtualizer",
            description: "Scroll through custom rows and their attachments.",
            build: |window, cx| virtualizer::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "table",
            group: "Legacy",
            title: "Table",
            description: "Gravity UI table component.",
            build: |window, cx| table::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "table_column_setup",
            group: "Legacy",
            title: "TableColumnSetup",
            description: "Select, sort, and restore table columns.",
            build: |window, cx| table_column_setup::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toc",
            group: "Navigation",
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
            group: "Data Display",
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
            title: "TabList",
            description: "Gravity UI tabs component.",
            build: |window, cx| tabs::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "accordion",
            group: "Data Display",
            title: "Accordion",
            description: "Gravity UI accordion component.",
            build: |window, cx| accordion::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "disclosure",
            group: "Data Display",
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
            id: "action_tooltip",
            group: "Overlays",
            title: "Action Tooltip",
            description: "Tooltips with a shortcut and action description.",
            build: |window, cx| action_tooltip::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "toaster",
            group: "Feedback",
            title: "Toaster",
            description: "Gravity UI toaster component.",
            build: |window, cx| toaster::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "overlay",
            group: "Feedback",
            title: "Overlay",
            description: "Gravity UI overlay component.",
            build: |window, cx| overlay::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "actions_panel",
            group: "Data Display",
            title: "Actions Panel",
            description: "Gravity UI actions panel component.",
            build: |window, cx| actions_panel::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "help_mark",
            group: "Utils",
            title: "Help Mark",
            description: "Gravity UI help mark component.",
            build: |window, cx| help_mark::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "hotkey",
            group: "Data Display",
            title: "Hotkey",
            description: "Gravity UI hotkey component.",
            build: |window, cx| hotkey::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "arrow_toggle",
            group: "Utils",
            title: "Arrow Toggle",
            description: "Gravity UI arrow toggle component.",
            build: |window, cx| arrow_toggle::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "color_picker",
            group: "Inputs",
            title: "Color Picker",
            description: "Gravity UI color picker component.",
            build: |window, cx| color_picker::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "palette",
            group: "Inputs",
            title: "Palette",
            description: "Gravity UI palette component.",
            build: |window, cx| palette::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "copy_to_clipboard",
            group: "Utils",
            title: "Copy To Clipboard",
            description: "Gravity UI copy to clipboard component.",
            build: |window, cx| copy_to_clipboard::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "control_label",
            group: "Utils",
            title: "Control Label",
            description: "Gravity UI control label component.",
            build: |window, cx| control_label::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "link",
            group: "Navigation",
            title: "Link",
            description: "Gravity UI link component.",
            build: |window, cx| link::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "divider",
            group: "Utils",
            title: "Divider",
            description: "Gravity UI divider component.",
            build: |window, cx| divider::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "portal",
            group: "Utils",
            title: "Portal",
            description: "Move content out of an ancestor's layout and clipping.",
            build: |window, cx| portal::section(window, cx).into_any_element(),
        },
        SectionInfo {
            id: "col",
            group: "Layout",
            title: "Col",
            description: "Gravity UI Col examples.",
            build: |window, cx| layout_stories::col("static", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "container",
            group: "Layout",
            title: "Container",
            description: "Gravity UI Container examples.",
            build: |window, cx| layout_stories::container("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "flex",
            group: "Layout",
            title: "Flex",
            description: "Gravity UI Flex examples.",
            build: |window, cx| layout_stories::flex("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "row",
            group: "Layout",
            title: "Row",
            description: "Gravity UI Row examples.",
            build: |window, cx| layout_stories::row("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "legacy_list",
            group: "Legacy",
            title: "List",
            description: "Gravity UI legacy List examples.",
            build: |window, cx| legacy_list::list("default", window, cx),
        },
        SectionInfo {
            id: "legacy_list_item",
            group: "Legacy",
            title: "List / Item",
            description: "Gravity UI legacy List item states.",
            build: |window, cx| legacy_list::item("default", window, cx),
        },
        SectionInfo {
            id: "legacy_menu",
            group: "Legacy",
            title: "Menu",
            description: "Gravity UI Menu examples.",
            build: |window, cx| legacy_menu::menu_example("default", window, cx).into_any_element(),
        },
        SectionInfo {
            id: "dropdown_menu",
            group: "Legacy",
            title: "DropdownMenu",
            description: "Gravity UI DropdownMenu examples.",
            build: |window, cx| {
                legacy_menu::dropdown_example("default", window, cx).into_any_element()
            },
        },
        SectionInfo {
            id: "layout",
            group: "Layout",
            title: "Layout",
            description: "Gravity UI layout component.",
            build: |window, cx| layout::section(window, cx).into_any_element(),
        },
    ];
    SECTIONS
}

pub mod accordion;
pub mod action_tooltip;
pub mod actions_panel;
pub mod alert;
pub mod arrow_toggle;
mod async_action;
pub mod avatar;
pub mod avatar_stack;
mod branding_example;
mod branding_palette;
pub mod breadcrumbs;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod clipboard_button;
mod clipboard_icon;
mod collapse_children;
mod color_generator;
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
mod file_hooks;
pub mod file_preview;
pub mod help_mark;
pub mod hotkey;
pub mod icons;
pub mod label;
pub mod layout;
mod layout_stories;
mod legacy_list;
mod legacy_menu;
pub mod link;
pub mod list;
mod list_drag_stories;
mod list_item_view;
mod list_stories;
pub mod list_virtualizer;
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
pub mod portal;
pub mod progress;
pub mod radio;
pub mod radio_group;
pub mod scroll_container;
pub mod segmented_radio_group;
pub mod select;
pub mod sheet;
pub mod skeleton;
pub mod slider;
pub mod spin;
pub mod stepper;
pub mod suggest;
pub mod switch;
pub mod table;
mod table_column_setup;
pub mod tabs;
mod text;
mod text_entry_stories;
pub mod text_input;
pub mod theme_provider;
pub mod toaster;
pub mod toc;
pub mod tooltip;
pub mod typography;
pub mod user;
pub mod user_label;
pub mod virtualizer;

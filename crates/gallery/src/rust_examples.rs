#[derive(Clone, Copy)]
pub(super) struct RustExample {
    pub(super) path: &'static str,
    pub(super) text: &'static str,
    pub(super) entry: &'static str,
    pub(super) line: usize,
}

macro_rules! example_file {
    ($file:literal, $function:expr) => {
        example_file!($file, None, $function)
    };
    ($file:literal, $implementation:expr, $function:expr) => {
        (
            concat!("crates/gallery/src/sections/", $file, ".rs"),
            include_str!(concat!("sections/", $file, ".rs")),
            $implementation,
            $function,
        )
    };
}

pub(super) fn source(section: &str, example: Option<&str>) -> Option<RustExample> {
    let function = if example.is_some() {
        "example"
    } else {
        "section"
    };
    let (path, text, implementation, function) = match (section, example) {
        (
            "list",
            Some(
                "drag-and-drop"
                | "drag-and-drop-virtualized"
                | "drag-and-drop-custom-row"
                | "drag-and-drop-in-sheet"
                | "drag-and-drop-in-sheet-virtualized"
                | "pragmatic-drag-and-drop"
                | "pragmatic-drag-and-drop-virtualized"
                | "dnd-kit"
                | "dnd-kit-virtualized",
            ),
        ) => example_file!(
            "list_drag_stories",
            Some("impl Render for ListDragStory"),
            "render"
        ),
        ("list", Some("default" | "sizes")) => example_file!("list_stories", "languages"),
        ("list", Some(_)) => example_file!("list_stories", "example"),
        ("select", Some("popup-width")) => example_file!("select_stories", "width_showcase"),
        ("select", Some("use-select-options")) => {
            example_file!("select_stories", "use_select_options")
        }
        ("select", Some("form")) => example_file!("select_stories", "form"),
        ("select", Some("with-action-buttons")) => example_file!("select_stories", "action_select"),
        ("select", Some("nullable-values")) => example_file!("select_stories", "nullable"),
        ("select", Some("with-user-options" | "with-user-selected-options")) => {
            example_file!("select_stories", "colored_options")
        }
        ("select", Some("with-mobile-custom-options")) => {
            example_file!("select_stories", "mobile_custom_options")
        }
        (
            "select",
            Some(
                "with-user-control-and-native-custom-icon"
                | "with-user-control-and-custom-placement",
            ),
        ) => example_file!("select_stories", "custom_trigger"),
        ("select", Some("with-custom-filter-section")) => {
            example_file!("select_stories", "custom_filter")
        }
        ("select", Some(_)) => example_file!("select_stories", "example"),
        ("table", Some("default")) => example_file!("table_stories", "plain_table"),
        ("table", Some(_)) => example_file!(
            "table_stories",
            Some("impl Render for StoryState"),
            "render"
        ),
        ("tabs", Some("content-overflow")) => {
            example_file!("tab_stories", Some("impl OverflowStory"), "tab_lists")
        }
        ("tabs", Some(_)) => {
            example_file!("tab_stories", Some("impl Render for TabStory"), "render")
        }
        ("text_input", Some("custom-theme")) => {
            example_file!("text_entry_stories", "showcase_states")
        }
        ("text_input", Some(_)) => example_file!("text_entry_stories", "text_input_example"),
        ("text_area", Some("showcase")) => example_file!("text_entry_stories", "area_showcase"),
        ("text_area", Some("custom-theme")) => {
            example_file!("text_entry_stories", "area_theme_column")
        }
        ("typography", Some(_)) => example_file!("typography_stories", "example"),
        ("accordion", _) => example_file!("accordion", function),
        ("action_tooltip", _) => example_file!("action_tooltip", function),
        ("actions_panel", Some("default")) => example_file!(
            "actions_panel",
            Some("impl ActionsPanelDemo"),
            "default_panel"
        ),
        ("actions_panel", Some(_)) => {
            example_file!("actions_panel", Some("impl ActionsPanelDemo"), "story")
        }
        ("actions_panel", None) => example_file!(
            "actions_panel",
            Some("impl Render for ActionsPanelDemo"),
            "render"
        ),
        ("alert", _) => example_file!("alert", function),
        ("arrow_toggle", _) => example_file!("arrow_toggle", function),
        ("async_action", _) => example_file!("async_action", "example"),
        ("avatar", _) => example_file!("avatar", function),
        ("avatar_stack", _) => example_file!("avatar_stack", function),
        ("branding_example", _) => example_file!("branding_example", "example"),
        ("branding_palette", _) => example_file!("branding_palette", "example"),
        ("breadcrumbs", _) => example_file!("breadcrumbs", function),
        ("button", Some("default")) => {
            example_file!("button", Some("impl ButtonDemo"), "default_button")
        }
        ("button", Some("view")) => example_file!("button", "view_matrix"),
        ("button", Some("size")) => example_file!("button", "sizes"),
        ("button", Some("icon")) => example_file!("button", "icons"),
        ("button", Some("disabled" | "selected" | "loading")) => {
            example_file!("button", "state_button")
        }
        ("button", Some("width")) => example_file!("button", "widths"),
        ("button", Some("pin")) => example_file!("button", "basic_pins"),
        ("button", Some("link")) => example_file!("button", "link_button"),
        ("button", Some("inside-text")) => example_file!("button", "inline_buttons"),
        ("button", _) => example_file!("button", Some("impl Render for ButtonDemo"), "render"),
        ("card", _) => example_file!("card", function),
        ("checkbox", _) => example_file!("checkbox", function),
        ("clipboard_button", _) => example_file!("clipboard_button", function),
        ("clipboard_icon", _) => example_file!("clipboard_icon", function),
        ("col", _) => example_file!("layout_stories", "col"),
        ("collapse_children", _) => example_file!("collapse_children", "example"),
        ("color_generator", _) => example_file!("color_generator", "example"),
        ("color_picker", _) => example_file!("color_picker", function),
        ("colors", _) => example_file!("colors", function),
        ("container", _) => example_file!("layout_stories", "container"),
        ("control_label", _) => example_file!("control_label", function),
        ("copy_to_clipboard", _) => example_file!("copy_to_clipboard", function),
        ("definition_list", _) => example_file!("definition_list", function),
        ("dialog", Some("default")) => {
            example_file!("dialog", Some("impl DialogStories"), "default_dialog")
        }
        ("dialog", Some("showcase")) => {
            example_file!("dialog", Some("impl DialogStories"), "showcase_dialog")
        }
        ("dialog", _) => example_file!("dialog", Some("impl Render for DialogDemo"), "render"),
        ("disclosure", _) => example_file!("disclosure", function),
        ("divider", _) => example_file!("divider", function),
        ("drawer", Some(_)) => {
            example_file!("drawer", Some("impl Render for DrawerStory"), "render")
        }
        ("drawer", None) => example_file!("drawer", Some("impl Render for DrawerDemo"), "render"),
        ("drop_zone", _) => example_file!("file_hooks", "drop_example"),
        ("dropdown_menu", _) => example_file!("legacy_menu", "dropdown_example"),
        ("file_drop_zone", _) => example_file!("file_drop_zone", function),
        ("file_input", _) => example_file!("file_hooks", "input_example"),
        ("file_preview", _) => example_file!("file_preview", function),
        ("flex", _) => example_file!("layout_stories", "flex"),
        ("help_mark", _) => example_file!("help_mark", function),
        ("hotkey", _) => example_file!("hotkey", function),
        ("icon", _) => example_file!("icons", "example"),
        ("icons", _) => example_file!("icons", function),
        ("label", _) => example_file!("label", function),
        ("layout", _) => example_file!("layout", function),
        ("legacy_list", _) => example_file!("legacy_list", "list"),
        ("legacy_list_item", _) => example_file!("legacy_list", "item"),
        ("legacy_menu", _) => example_file!("legacy_menu", "menu_example"),
        ("link", Some("showcase")) => {
            example_file!("link", Some("impl Render for LinkShowcase"), "render")
        }
        ("link", _) => example_file!("link", function),
        ("list", _) => example_file!("list", function),
        ("list_item_view", _) => example_file!("list_item_view", function),
        ("list_virtualizer", _) => example_file!("list_virtualizer", function),
        ("loader", _) => example_file!("loader", function),
        ("menu", _) => example_file!("menu", function),
        ("modal", Some(_)) => example_file!("modal", Some("impl ModalStories"), "modal"),
        ("modal", None) => example_file!("modal", Some("impl Render for ModalDemo"), "render"),
        ("number_input", Some("step")) => example_file!("number_input", "step_fields"),
        ("number_input", _) => example_file!("number_input", "fields"),
        ("overlay", _) => example_file!("overlay", function),
        ("overview", _) => example_file!("overview", "landing"),
        ("pagination", _) => {
            example_file!(
                "pagination",
                Some("impl Render for PaginationDemo"),
                "render"
            )
        }
        ("palette", _) => example_file!("palette", function),
        ("password_input", _) => example_file!("text_entry_stories", "password_example"),
        ("pin_input", _) => example_file!("pin_input", function),
        ("placeholder_container", _) => example_file!("placeholder_container", function),
        ("popover", _) => example_file!("popover", function),
        ("popup", _) => example_file!("popup", function),
        ("portal", _) => example_file!("portal", function),
        ("progress", _) => example_file!("progress", function),
        ("radio", _) => example_file!("radio", function),
        ("radio_group", _) => example_file!("radio_group", function),
        ("row", _) => example_file!("layout_stories", "row"),
        ("scroll_container", _) => example_file!("scroll_container", "section"),
        ("segmented_radio_group", _) => example_file!("segmented_radio_group", function),
        ("select", _) => example_file!("select", function),
        ("sheet", _) => example_file!("sheet", function),
        ("skeleton", _) => example_file!("skeleton", function),
        ("slider", _) => example_file!("slider", function),
        ("spin", _) => example_file!("spin", function),
        ("stepper", _) => example_file!("stepper", function),
        ("suggest", _) => example_file!("suggest", function),
        ("switch", _) => example_file!("switch", function),
        ("table", _) => example_file!("table", function),
        ("table_column_setup", _) => example_file!("table_column_setup", function),
        ("tabs", _) => example_file!("tabs", function),
        ("text", Some("with-custom-element-render")) => {
            example_file!("text", "custom_element_button")
        }
        ("text", _) => example_file!("text", function),
        ("text-wrapping", _) => example_file!("typography", "wrapping_section"),
        ("text_area", _) => example_file!("text_entry_stories", "text_area_example"),
        ("text_input", _) => example_file!("text_input", function),
        ("theme_provider", _) => example_file!("theme_provider", function),
        ("toaster", _) => example_file!("toaster", function),
        ("toc", _) => example_file!("toc", function),
        ("tooltip", _) => example_file!("tooltip", function),
        ("typography", _) => example_file!("typography", function),
        ("user", _) => example_file!("user", function),
        ("user_label", _) => example_file!("user_label", function),
        ("virtualizer", _) => example_file!("virtualizer", function),
        _ => return None,
    };
    let (line, entry) = source_entry(text, implementation, function).unwrap_or((1, text));
    Some(RustExample {
        path,
        text,
        entry,
        line,
    })
}

fn source_entry<'a>(
    text: &'a str,
    implementation: Option<&str>,
    function: &str,
) -> Option<(usize, &'a str)> {
    let mut offset = 0;
    let mut lines = text.split_inclusive('\n').enumerate().map(|(line, code)| {
        let start = offset;
        offset += code.len();
        (line, start, code)
    });
    let (indent, end) = if let Some(implementation) = implementation {
        lines.find(|(_, _, line)| line.strip_suffix(" {\n") == Some(implementation))?;
        ("    ", "\n    }\n")
    } else {
        ("", "\n}\n")
    };
    let (line, start, _) = lines
        .take_while(|(_, _, line)| implementation.is_none() || *line != "}\n")
        .find(|(_, _, line)| {
            let Some(line) = line.strip_prefix(indent) else {
                return false;
            };
            line.strip_prefix("fn ")
                .or_else(|| line.strip_prefix("pub fn "))
                .or_else(|| line.strip_prefix("pub(super) fn "))
                .or_else(|| line.strip_prefix("pub(crate) fn "))
                .or_else(|| line.strip_prefix("pub(in crate::sections) fn "))
                .and_then(|declaration| declaration.strip_prefix(function))
                .is_some_and(|signature| signature.starts_with('('))
        })?;
    let source = &text[start..];
    let (body, _) = source.split_once(end)?;
    Some((line + 1, &source[..body.len() + end.len() - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sections;
    use serde::Deserialize;
    use std::collections::BTreeMap;

    #[derive(Deserialize)]
    struct Route {
        section: String,
        example: Option<String>,
    }

    #[test]
    fn native_sections_and_pinned_routes_have_rust_source() {
        let sections = sections::all();
        for section in &sections {
            let actual = source(section.id, None).unwrap_or_else(|| panic!("{}", section.id));
            assert!(actual.line > 1 && actual.text.contains(actual.entry));
            for example in section.examples() {
                let actual = source(section.id, Some(example.id))
                    .unwrap_or_else(|| panic!("{}/{}", section.id, example.id));
                assert!(actual.line > 1 && actual.text.contains(actual.entry));
            }
        }
        let routes: BTreeMap<String, Route> = serde_json::from_str(include_str!(
            "../../../assets/gravity/uikit-doc-routes.json"
        ))
        .unwrap();
        let mut stories = 0;
        for (route, target) in routes {
            if target.example.is_some() {
                stories += 1;
            }
            assert!(
                source(&target.section, target.example.as_deref()).is_some(),
                "{route}",
            );
        }
        assert_eq!(stories, 471);
    }

    #[test]
    fn example_source_follows_the_actual_rust_dispatch() {
        for (section, example, file, signature) in [
            ("overview", None, "overview.rs", "fn landing("),
            (
                "list",
                Some("drag-and-drop"),
                "list_drag_stories.rs",
                "fn render(",
            ),
            ("list", Some("default"), "list_stories.rs", "fn languages("),
            (
                "typography",
                Some("variants"),
                "typography_stories.rs",
                "fn example(",
            ),
            (
                "select",
                Some("default"),
                "select_stories.rs",
                "fn example(",
            ),
            (
                "text_input",
                Some("default"),
                "text_entry_stories.rs",
                "fn text_input_example(",
            ),
            ("text_input", None, "text_input.rs", "fn section("),
            (
                "legacy_menu",
                Some("default"),
                "legacy_menu.rs",
                "fn menu_example(",
            ),
            ("col", Some("static"), "layout_stories.rs", "fn col("),
            ("row", None, "layout_stories.rs", "fn row("),
        ] {
            let actual = source(section, example).unwrap();
            assert!(actual.path.ends_with(file), "{}", actual.path);
            assert!(actual.entry.lines().next().unwrap().contains(signature));
            assert_eq!(
                actual.text.lines().nth(actual.line - 1),
                actual.entry.lines().next(),
            );
            assert!(actual.entry.ends_with('}'));
        }
    }

    #[test]
    fn stateful_stories_show_the_component_builders() {
        for (section, example, builder) in [
            ("button", "default", "Button::new"),
            ("button", "loading", ".loading("),
            ("dialog", "default", "Dialog::new"),
            ("dialog", "showcase", "Dialog::new"),
            ("drawer", "default", "Drawer::new"),
            ("modal", "default", "Modal::new"),
            ("list", "default", "List::new"),
            ("list", "drag-and-drop", "List::new"),
            ("link", "showcase", "Link::new"),
            ("select", "popup-width", ".match_popup_width()"),
            ("select", "form", "Select::new"),
            ("select", "with-action-buttons", ".render_popup("),
            ("select", "with-user-selected-options", ".render_selection("),
            ("select", "with-custom-filter-section", ".filter_option("),
            ("table", "default", "Table::new"),
            ("text_area", "showcase", ".resize_vertical(true)"),
            ("text_area", "custom-theme", ".style_overrides("),
            ("text_input", "custom-theme", ".style_overrides("),
            ("number_input", "step", ".step(1.25)"),
            ("pagination", "default", "Pagination::new"),
            ("tabs", "default", "Tabs::new"),
            ("tabs", "content-overflow", "TabsOverflow::Scroll"),
        ] {
            let source = source(section, Some(example)).unwrap();
            assert!(source.entry.contains(builder), "{section}/{example}");
            assert_ne!(source.entry, source.text);
            assert_eq!(
                source.text.lines().nth(source.line - 1),
                source.entry.lines().next()
            );
        }
    }
}

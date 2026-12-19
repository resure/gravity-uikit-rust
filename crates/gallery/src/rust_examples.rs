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

macro_rules! render_example {
    ($file:literal, $view:ident) => {
        example_file!(
            $file,
            Some(concat!("impl Render for ", stringify!($view))),
            "render"
        )
    };
}

pub(super) fn source(section: &str, example: Option<&str>) -> Option<RustExample> {
    let function = if example.is_some() {
        "example"
    } else {
        "section"
    };
    let tooltip_function = match example {
        Some("default") => "default_tooltip",
        Some("delay-group") => "delay_group",
        Some("only-focus") => "only_focus",
        Some("long-text") => "long_text",
        Some(id) => id,
        None => "section",
    };
    let indicator_function = match example {
        Some("showcase-story") => "showcase",
        Some("with-tooltip") => "with_tooltip",
        Some("direction") => "directions",
        Some(id) => id,
        None => "section",
    };
    let (path, text, implementation, function) = match (section, example) {
        ("list", Some("drag-and-drop" | "pragmatic-drag-and-drop" | "dnd-kit")) => {
            example_file!("list_drag_stories", Some("impl SortableList"), "sortable")
        }
        (
            "list",
            Some(
                "drag-and-drop-virtualized"
                | "pragmatic-drag-and-drop-virtualized"
                | "dnd-kit-virtualized",
            ),
        ) => example_file!(
            "list_drag_stories",
            Some("impl SortableList"),
            "virtualized"
        ),
        ("list", Some("drag-and-drop-custom-row")) => example_file!(
            "list_drag_stories",
            Some("impl SortableList"),
            "speaker_row"
        ),
        ("list", Some("drag-and-drop-in-sheet" | "drag-and-drop-in-sheet-virtualized")) => {
            example_file!("list_drag_stories", Some("impl ListDragStory"), "sheet")
        }
        ("list", Some("default")) => example_file!("list_stories", "languages"),
        ("list", Some("sizes")) => example_file!("list_stories", "sizes"),
        ("list", Some("sections")) => example_file!("list_stories", "sections"),
        ("list", Some("item-content")) => example_file!("list_stories", "item_content"),
        ("list", Some("item-slots")) => example_file!("list_stories", "item_slots"),
        ("list", Some("single-selection")) => example_file!("list_stories", "single_selection"),
        ("list", Some("virtualized")) => example_file!("list_stories", "virtualized"),
        ("list", Some("custom-markup")) => example_file!("list_stories", "custom_markup"),
        ("list", Some("links")) => example_file!("list_stories", "links"),
        ("list", Some("actions")) => {
            example_file!("list_stories", Some("impl InteractiveStory"), "actions")
        }
        ("list", Some("controlled-activation")) => example_file!(
            "list_stories",
            Some("impl InteractiveStory"),
            "controlled_activation"
        ),
        ("list", Some("multiple-selection")) => example_file!(
            "list_stories",
            Some("impl InteractiveStory"),
            "multiple_selection"
        ),
        ("list", Some("interactive-rows")) => example_file!(
            "list_stories",
            Some("impl InteractiveStory"),
            "interactive_rows"
        ),
        ("list", Some("focus-owner")) => render_example!("list_stories", FocusOwner),
        ("select", Some("popup-width")) => example_file!("select_stories", "width_showcase"),
        ("select", Some("use-select-options")) => {
            example_file!("select_stories", "use_select_options")
        }
        ("select", Some("form")) => example_file!("select_stories", "form"),
        ("select", Some("with-action-buttons")) => example_file!("select_stories", "action_select"),
        ("select", Some("nullable-values")) => example_file!("select_stories", "nullable"),
        ("select", Some("with-mobile-custom-options")) => {
            example_file!("select_stories", "mobile_custom_options")
        }
        ("select", Some("with-custom-filter-section")) => {
            example_file!("select_stories", "custom_filter")
        }
        ("select", Some("with-user-options")) => example_file!("select_stories", "user_options"),
        ("select", Some("with-user-selected-options")) => {
            example_file!("select_stories", "user_selected_options")
        }
        ("select", Some("with-user-control-and-native-custom-icon")) => {
            example_file!("select_stories", "custom_icon")
        }
        ("select", Some("with-user-control-and-custom-placement")) => {
            example_file!("select_stories", "custom_placement")
        }
        ("select", Some("default")) => example_file!("select_stories", "default_select"),
        ("select", Some("simple")) => example_file!("select_stories", "simple_select"),
        ("select", Some("with-groups")) => example_file!("select_stories", "grouped_select"),
        ("select", Some("with-disabled-options")) => {
            example_file!("select_stories", "disabled_options")
        }
        ("select", Some("with-selection-summary")) => {
            example_file!("select_stories", "selection_summary")
        }
        ("select", Some("with-virtualized-list")) => {
            example_file!("select_stories", "virtualized_select")
        }
        ("select", Some("with-custom-renderer-and-tooltip-at-disabled-item")) => {
            example_file!("select_stories", "disabled_tooltip")
        }
        ("select", Some("with-custom-popup")) => example_file!("select_stories", "custom_popup"),
        ("select", Some("with-outside-error")) => example_file!("select_stories", "outside_error"),
        ("select", Some("with-inside-error")) => example_file!("select_stories", "inside_error"),
        ("select", Some("with-counter")) => example_file!("select_stories", "counter_select"),
        ("select", Some("with-custom-counter")) => {
            example_file!("select_stories", "custom_counter")
        }
        ("table", Some("default")) => example_file!("table_stories", "plain_table"),
        ("table", Some("empty-custom" | "empty-default")) => {
            example_file!("table_stories", "empty_table")
        }
        ("table", Some("row-interactive")) => example_file!("table_stories", "interactive_table"),
        ("table", Some("on-row-click")) => example_file!("table_stories", "clickable_table"),
        ("table", Some("adaptive")) => example_file!("table_stories", "adaptive"),
        ("table", Some("hoc-with-table-actions")) => {
            example_file!("table_stories", "actions_story")
        }
        ("table", Some("hoc-with-table-copy")) => example_file!("table_stories", "copy_table"),
        ("table", Some("hoc-with-table-selection")) => {
            example_file!("table_stories", Some("impl StoryState"), "selection_table")
        }
        ("table", Some("hoc-with-table-sorting")) => {
            example_file!("table_stories", Some("impl StoryState"), "sorting_table")
        }
        ("table", Some(_)) => {
            example_file!("table_stories", Some("impl StoryState"), "settings_control")
        }
        ("tabs", Some("content-overflow")) => {
            example_file!("tab_stories", Some("impl OverflowStory"), "tab_lists")
        }
        ("tabs", Some("default")) => example_file!("tab_stories", "default_tabs"),
        ("tabs", Some("activate-on-focus")) => {
            example_file!("tab_stories", "activate_on_focus_tabs")
        }
        ("tabs", Some("icon")) => example_file!("tab_stories", "icon_tabs"),
        ("tabs", Some("counter")) => example_file!("tab_stories", "counter_tabs"),
        ("tabs", Some("label")) => example_file!("tab_stories", "label_tabs"),
        ("tabs", Some("custom-width")) => example_file!("tab_stories", "custom_width_tabs"),
        ("tabs", Some("custom-children")) => example_file!("tab_stories", "custom_children_tabs"),
        ("tabs", Some("tooltip-wrap")) => example_file!("tab_stories", "tooltip_wrap_tabs"),
        ("tabs", Some("custom-component")) => example_file!("tab_stories", "custom_component_tabs"),
        ("tabs", Some("link")) => example_file!("tab_stories", "link_tabs"),
        ("tabs", Some("panels")) => example_file!("tab_stories", "panel_tabs"),
        ("text_input", Some("default")) => example_file!("text_entry_stories", "default_input"),
        ("text_area", Some("inside-disclosure")) => {
            example_file!("text_entry_stories", "inside_disclosure")
        }
        ("password_input", Some("with-generate-random-value")) => {
            example_file!("text_entry_stories", "password_with_generator")
        }
        ("text_input", Some("custom-theme")) => {
            example_file!("text_entry_stories", "showcase_states")
        }
        ("text_input", Some(_)) => example_file!("text_entry_stories", "text_input_example"),
        ("text_area", Some("showcase")) => example_file!("text_entry_stories", "area_showcase"),
        ("text_area", Some("custom-theme")) => {
            example_file!("text_entry_stories", "area_theme_column")
        }
        ("typography", Some(_)) => render_example!("typography_stories", TypographyStory),
        ("accordion", Some(id)) => example_file!(
            "accordion",
            match id {
                "default" => "defaults",
                "playground" => "playground",
                "disabled" => "disabled",
                "size" => "sizes",
                "multiple" => "multiple",
                "view" => "views",
                "with-custom-summary" => "custom",
                _ => return None,
            }
        ),
        ("accordion", None) => example_file!("accordion", "section"),
        ("action_tooltip", _) => example_file!("action_tooltip", tooltip_function),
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
        ("alert", Some("default")) => example_file!("alert", "default_alert"),
        ("alert", Some("title-only")) => example_file!("alert", "title_only"),
        ("alert", Some("without-close-btn")) => example_file!("alert", "without_close"),
        ("alert", Some("custom-icon")) => example_file!("alert", "custom_icon"),
        ("alert", Some("theme")) => example_file!("alert", "themes"),
        ("alert", Some("size")) => example_file!("alert", "sizes"),
        ("alert", Some("corners")) => example_file!("alert", "corners"),
        ("alert", Some("view")) => example_file!("alert", "views"),
        ("alert", Some("layout")) => example_file!("alert", "layouts"),
        ("alert", Some("actions-layout")) => example_file!("alert", "actions_layout"),
        ("alert", Some("actions")) => example_file!("alert", "actions"),
        ("alert", Some("align")) => example_file!("alert", "alignment"),
        ("alert", Some("content-width")) => render_example!("alert", Draft),
        ("alert", None) => example_file!("alert", "section"),
        ("arrow_toggle", _) => example_file!("arrow_toggle", function),
        ("async_action", _) => render_example!("async_action", AsyncActionDemo),
        ("avatar", Some(story)) => {
            let function = match story {
                "image" => "image_avatar",
                "image-src-set" => "density_avatar",
                "image-fallback" => "fallback_avatar",
                "icon" => "icon_avatar",
                "text" => "text_avatar",
                "text-initials" => "initials_avatar",
                "with-border" => "bordered_avatar",
                "avatar-showcase" => "avatar_showcase",
                _ => return None,
            };
            example_file!("avatar", function)
        }
        ("avatar", None) => example_file!("avatar", "section"),
        ("avatar_stack", Some(story)) => {
            let function = match story {
                "default" => "default_stack",
                "single-item" => "single_item",
                "more-button" => "more_button",
                "total" => "total_stack",
                "more-button-omit" => "omit_badge",
                "custom-more-button" => "custom_more",
                _ => return None,
            };
            example_file!("avatar_stack", function)
        }
        ("avatar_stack", None) => render_example!("avatar_stack", AvatarStackDemo),
        ("branding_example", _) => render_example!("branding_example", BrandingExample),
        ("branding_palette", _) => render_example!("branding_palette", PaletteGenerator),
        ("breadcrumbs", Some(id)) => example_file!(
            "breadcrumbs",
            match id {
                "default" => "default_story",
                "events" => "event_story",
                "links" => "link_story",
                "landmarks" => "landmark_story",
                "root-context" => "root_context_story",
                "separator" => "separator_story",
                "with-icons" => "with_icons_story",
                "disabled-items" => "disabled_items_story",
                "end-content" => "end_content_story",
                "client-navigation" => "client_navigation_story",
                "mutable-content" => "mutable_story",
                _ => return None,
            }
        ),
        ("breadcrumbs", None) => example_file!("breadcrumbs", "section"),
        ("button", Some("default")) => {
            example_file!("button", Some("impl ButtonDemo"), "default_button")
        }
        ("button", Some("view")) => example_file!("button", "view_matrix"),
        ("button", Some("size")) => example_file!("button", "sizes"),
        ("button", Some("icon")) => example_file!("button", "icons"),
        ("button", Some("disabled")) => example_file!("button", "disabled_button"),
        ("button", Some("selected")) => example_file!("button", "selected_button"),
        ("button", Some("loading")) => example_file!("button", "loading_button"),
        ("button", Some("custom")) => example_file!("button", "custom_button"),
        ("button", Some("width")) => example_file!("button", "widths"),
        ("button", Some("pin")) => example_file!("button", "basic_pins"),
        ("button", Some("link")) => example_file!("button", "link_button"),
        ("button", Some("inside-text")) => example_file!("button", "inline_buttons"),
        ("button", _) => example_file!("button", Some("impl Render for ButtonDemo"), "render"),
        ("card", Some(id)) => example_file!(
            "card",
            match id {
                "default" => "default_card",
                "size" => "size_cards",
                "theme" => "theme_cards",
                "view" => "view_cards",
                "action-type" => "action_cards",
                "selection-type" => "selection_cards",
                "custom" => "custom_card",
                _ => return None,
            }
        ),
        ("card", None) => example_file!("card", "section"),
        ("checkbox", _) => example_file!("checkbox", indicator_function),
        ("clipboard_button", Some("default")) => {
            example_file!("clipboard_button", "default_button")
        }
        ("clipboard_button", Some("size")) => example_file!("clipboard_button", "button_sizes"),
        ("clipboard_button", Some("with-custom-icon-position")) => {
            example_file!("clipboard_button", "icon_positions")
        }
        ("clipboard_button", None) => example_file!("clipboard_button", "section"),
        ("clipboard_icon", _) => example_file!("clipboard_icon", "example"),
        ("col", _) => example_file!("layout_stories", "col"),
        ("collapse_children", _) => example_file!("collapse_children", "example"),
        ("color_generator", _) => render_example!("color_generator", ColorGenerator),
        ("color_picker", Some(_)) => example_file!("color_picker", "example"),
        ("color_picker", None) => render_example!("color_picker", ColorPickerDemo),
        ("colors", _) => render_example!("colors", ColorsDemo),
        ("container", _) => example_file!("layout_stories", "container"),
        ("control_label", _) => example_file!("control_label", function),
        ("copy_to_clipboard", _) => render_example!("copy_to_clipboard", CopyToClipboardDemo),
        ("definition_list", _) => example_file!("definition_list", function),
        ("dialog", Some("default")) => {
            example_file!("dialog", Some("impl DialogStories"), "default_dialog")
        }
        ("dialog", Some("showcase")) => {
            example_file!("dialog", Some("impl DialogStories"), "showcase_dialog")
        }
        ("dialog", _) => example_file!("dialog", Some("impl Render for DialogDemo"), "render"),
        ("disclosure", Some("default")) => example_file!("disclosure", "default_summary"),
        ("disclosure", Some("size")) => example_file!("disclosure", "sizes"),
        ("disclosure", Some("arrow-position")) => example_file!("disclosure", "arrow_positions"),
        ("disclosure", Some("custom")) => example_file!("disclosure", "custom_button"),
        ("disclosure", None) => example_file!("disclosure", "section"),
        ("divider", _) => example_file!("divider", function),
        ("drawer", Some(id)) => example_file!(
            "drawer",
            Some("impl DrawerStory"),
            match id {
                "default" => "default_drawer",
                "disable-transition" => "disable_transition",
                "disable-portal" => "disable_portal",
                "hide-veil" => "hide_veil",
                "resizable" => "resizable",
                "content-overflow" => "content_overflow",
                "initial-auto-focus" => "auto_focus",
                _ => return None,
            }
        ),
        ("drawer", None) => example_file!("drawer", Some("impl Render for DrawerDemo"), "render"),
        ("drop_zone", _) => example_file!("file_hooks", "drop_example"),
        ("dropdown_menu", _) => example_file!("legacy_menu", "dropdown_example"),
        ("file_drop_zone", Some(_)) => example_file!("file_drop_zone", "example"),
        ("file_drop_zone", None) => render_example!("file_drop_zone", FileDropZoneDemo),
        ("file_input", _) => example_file!("file_hooks", "input_example"),
        ("file_preview", Some(_)) => example_file!("file_preview", "example"),
        ("file_preview", None) => render_example!("file_preview", FilePreviewDemo),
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
        ("link", Some("playground")) => example_file!("link", "playground"),
        ("link", Some("default")) => example_file!("link", "default_link"),
        ("link", Some("view")) => example_file!("link", "link_views"),
        ("link", None) => example_file!("link", "section"),
        ("list", None) => render_example!("list", ListDemo),
        ("list_item_view", Some("nesting")) => render_example!("list_item_view", Nesting),
        ("list_item_view", id) => example_file!(
            "list_item_view",
            match id {
                Some("default") => "default_row",
                Some("drag-handle") => "drag_handle",
                Some("custom-element") => "custom_element",
                Some(name @ ("sizes" | "slots" | "states" | "selection")) => name,
                _ => "showcase",
            }
        ),
        ("list_virtualizer", _) => example_file!("list_virtualizer", function),
        ("loader", Some("default")) => example_file!("loader", "default_loader"),
        ("loader", Some("size")) => example_file!("loader", "size_story"),
        ("loader", None) => example_file!("loader", "section"),
        ("menu", Some("context")) => render_example!("menu", ContextStory),
        ("menu", Some(story)) => {
            let function = match story {
                "default" => "default_menu",
                "icon-story" => "icon_items",
                "full-featured" => "full_featured",
                "inside-sheet" => "inside_sheet",
                "inside-popup" => "inside_popup",
                "inside-modal" => "inside_modal",
                id => id,
            };
            example_file!("menu", function)
        }
        ("menu", None) => render_example!("menu", MenuDemo),
        ("modal", Some(_)) => example_file!("modal", Some("impl ModalStories"), "modal"),
        ("modal", None) => example_file!("modal", Some("impl Render for ModalDemo"), "render"),
        ("number_input", Some("default")) => example_file!("number_input", "default_fields"),
        ("number_input", Some("behaviour")) => example_file!("number_input", "behaviour_fields"),
        ("number_input", Some("sizes")) => example_file!("number_input", "sizes_fields"),
        ("number_input", Some("errors")) => example_file!("number_input", "errors_fields"),
        ("number_input", Some("view")) => example_file!("number_input", "view_fields"),
        ("number_input", Some("controls")) => example_file!("number_input", "controls_fields"),
        ("number_input", Some("additional-content")) => {
            example_file!("number_input", "additional_content_fields")
        }
        ("number_input", Some("step")) => example_file!("number_input", "step_fields"),
        ("number_input", Some("min-max")) => example_file!("number_input", "min_max_fields"),
        ("number_input", Some("text-hints")) => example_file!("number_input", "text_hints_fields"),
        ("number_input", None) => example_file!("number_input", "section"),
        ("overlay", _) => example_file!("overlay", function),
        ("overview", _) => example_file!("overview", "landing"),
        ("pagination", Some(story)) => {
            let function = match story {
                "default" => "default_pages",
                "total-unknown" => "total_unknown",
                "hide-pages" => "hide_pages",
                "pages-set" => "pages_set",
                "with-custom-component" => "custom_component",
                "with-anchor-component" => "anchor_component",
                "compact" | "view" => story,
                _ => return None,
            };
            example_file!("pagination", Some("impl Stories<'_>"), function)
        }
        ("pagination", None) => render_example!("pagination", PaginationDemo),
        ("palette", Some(id)) => example_file!(
            "palette",
            match id {
                "default" => "emoji_palette",
                "single-select" => "single_palette",
                "disabled" => "disabled_story",
                "sizes" => "sizes_story",
                "columns" => "columns_story",
                "icons" => "icon_palette",
                "alphabet" => "alphabet_palette",
                _ => return None,
            }
        ),
        ("palette", None) => example_file!("palette", "section"),
        ("password_input", _) => example_file!("text_entry_stories", "default_password"),
        ("pin_input", Some("default")) => example_file!("pin_input", "default_pin"),
        ("pin_input", Some("length")) => example_file!("pin_input", "length_pin"),
        ("pin_input", Some("size")) => example_file!("pin_input", "size_pin"),
        ("pin_input", Some("type")) => example_file!("pin_input", "type_pin"),
        ("pin_input", Some("initial-value")) => example_file!("pin_input", "initial_value_pin"),
        ("pin_input", Some("disabled")) => example_file!("pin_input", "disabled_pin"),
        ("pin_input", Some("placeholder")) => example_file!("pin_input", "placeholder_pin"),
        ("pin_input", Some("mask")) => example_file!("pin_input", "mask_pin"),
        ("pin_input", Some("invalid")) => example_file!("pin_input", "invalid_pin"),
        ("pin_input", Some("invalid-message")) => example_file!("pin_input", "invalid_message_pin"),
        ("pin_input", Some("with-note")) => example_file!("pin_input", "with_note_pin"),
        ("pin_input", Some("responsive")) => example_file!("pin_input", "responsive_pin"),
        ("pin_input", Some("with-label")) => example_file!("pin_input", "with_label_pin"),
        ("pin_input", None) => render_example!("pin_input", PinInputDemo),
        ("placeholder_container", _) => example_file!("placeholder_container", function),
        ("popover", Some(id)) => example_file!(
            "popover",
            match id {
                "default" => "story_popover",
                "delay" => "delayed_popovers",
                "only-click" => "click_popover",
                "disabled" => "disabled_popover",
                "safe-polygon" => "safe_polygon_popover",
                "focus-management" => "focus_story_popover",
                _ => return None,
            }
        ),
        ("popover", None) => example_file!("popover", "section"),
        ("popup", Some("default")) => example_file!("popup", "default_popup"),
        ("popup", Some("placement")) => example_file!("popup", "placement_board"),
        ("popup", Some("position")) => example_file!("popup", "position_popup"),
        ("popup", None) => render_example!("popup", PopupDemo),
        ("portal", Some(_)) => example_file!("portal", "example"),
        ("portal", None) => render_example!("portal", PortalDemo),
        ("progress", Some(id)) => example_file!(
            "progress",
            match id {
                "default" => "default_bar",
                "theme" => "themed_bars",
                "custom" => "custom",
                "stack" => "stacked_bars",
                "size" => "sized_bars",
                "animation" => "animation_bar",
                "color-stops" => "color_stops",
                _ => return None,
            }
        ),
        ("progress", None) => example_file!("progress", "section"),
        ("radio", _) => example_file!("radio", indicator_function),
        ("radio_group", _) => example_file!("radio_group", indicator_function),
        ("row", _) => example_file!("layout_stories", "row"),
        ("scroll_container", _) => example_file!("scroll_container", "section"),
        ("segmented_radio_group", _) => example_file!("segmented_radio_group", indicator_function),
        ("select", None) => render_example!("select", SelectDemo),
        ("sheet", Some(id)) => example_file!(
            "sheet",
            Some("impl SheetStory"),
            match id {
                "default" => "default_sheet",
                "multiple-sheets" => "multiple_sheets",
                "with-menu-showcase" => "with_menu",
                _ => return None,
            }
        ),
        ("sheet", None) => render_example!("sheet", SheetDemo),
        ("skeleton", Some("default")) => example_file!("skeleton", "default_skeleton"),
        ("skeleton", Some("animations-gradient")) => example_file!("skeleton", "gradient_skeleton"),
        ("skeleton", Some("animations-pulse")) => example_file!("skeleton", "pulse_skeleton"),
        ("skeleton", Some("animations-none")) => example_file!("skeleton", "none_skeleton"),
        ("skeleton", Some("sizes")) => example_file!("skeleton", "sizes_story"),
        ("skeleton", Some("text-shape")) => example_file!("skeleton", "text_story"),
        ("skeleton", Some("skeleton-showcase-story")) => {
            example_file!("skeleton", "person_list_story")
        }
        ("skeleton", None) => example_file!("skeleton", "section"),
        ("slider", Some("default")) => example_file!("slider", "default_slider"),
        ("slider", Some("showcase")) => example_file!("slider", "showcase_slider"),
        ("slider", None) => render_example!("slider", SliderDemo),
        ("spin", Some("default")) => example_file!("spin", "default_spin"),
        ("spin", Some("size")) => example_file!("spin", "size_story"),
        ("spin", Some("custom")) => example_file!("spin", "custom_spin"),
        ("spin", None) => example_file!("spin", "section"),
        ("stepper", Some(id)) => example_file!(
            "stepper",
            match id {
                "default" => "default_stepper",
                "view" => "view_stepper",
                "size" => "size_story",
                "disabled" => "disabled_stepper",
                "custom-icons" => "custom_icons_stepper",
                "custom-separator" => "custom_separator_stepper",
                "with-floating-elements" => "floating_stepper",
                "interactive-showcase" => "interactive_stepper",
                _ => return None,
            }
        ),
        ("stepper", None) => example_file!("stepper", "section"),
        ("suggest", Some(id)) => example_file!(
            "suggest",
            Some("impl SuggestFixture"),
            match id {
                "default" => "default_field",
                "popup-width" => "popup_width",
                "with-clear-button" => "with_clear_button",
                "with-loading" => "with_loading",
                "loading-states" => "loading_states",
                "custom-popup-content" => "custom_popup_content",
                "long-options" => "long_options",
                "custom-input" => "custom_input",
                _ => id,
            }
        ),
        ("suggest", None) => example_file!("suggest", "section"),
        ("switch", _) => example_file!("switch", indicator_function),
        ("table", None) => render_example!("table", TableDemo),
        ("table_column_setup", Some("immediate-mode")) => {
            render_example!("table_column_setup", ImmediateDemo)
        }
        ("table_column_setup", story) => example_file!(
            "table_column_setup",
            match story {
                None | Some("default") => "basic",
                Some("with-sticky-columns") => "sticky_items",
                Some("with-status") => "with_status",
                Some("with-custom-switcher") => "custom_switcher",
                Some("popup-width") => "popup_width",
                Some("with-complex-titles") => "complex_items",
                Some(id) => id,
            }
        ),
        ("tabs", None) => render_example!("tabs", TabsDemo),
        ("text", Some("with-custom-element-render")) => {
            example_file!("text", "custom_element_button")
        }
        ("text", Some("using-text-utilities")) => example_file!("text", "text_utilities"),
        ("text", Some("ellipsis")) => example_file!("text", "ellipsis"),
        ("text", Some("word-break")) => example_file!("text", "word_break"),
        ("text", Some("label-with-controlled-focus")) => example_file!("text", "controlled_label"),
        ("text", _) => example_file!("text", "default_text"),
        ("text-wrapping", _) => example_file!("typography", "wrapping_section"),
        ("text_area", _) => example_file!("text_entry_stories", "default_area"),
        ("text_input", None) => render_example!("text_input", TextInputDemo),
        ("theme_provider", Some(_)) => render_example!("theme_provider", ScopedStory),
        ("theme_provider", None) => render_example!("theme_provider", ThemeDemo),
        ("toaster", Some("default")) => render_example!("toaster", ToasterStory),
        ("toaster", Some("toast-playground")) => example_file!("toaster", "playground"),
        ("toaster", None) => example_file!("toaster", "section"),
        ("toc", Some(_)) => render_example!("toc", TocStory),
        ("toc", None) => render_example!("toc", TocDemo),
        ("tooltip", _) => example_file!("tooltip", tooltip_function),
        ("typography", None) => render_example!("typography", TypographyDemo),
        ("user", Some("default")) => example_file!("user", "default_user"),
        ("user", Some("user-showcase")) => example_file!("user", "user_showcase"),
        ("user", None) => example_file!("user", "section"),
        ("user_label", Some(story)) => {
            let function = match story {
                "default" => "person_label",
                "image" => "image_label",
                "email" => "email_label",
                "empty" => "empty_label",
                "long-text" => "long_text",
                "user-label-showcase" => "label_showcase",
                id => id,
            };
            example_file!("user_label", function)
        }
        ("user_label", None) => render_example!("user_label", UserLabelDemo),
        ("virtualizer", _) => render_example!("virtualizer", Archive),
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
    fn sheet_examples_show_their_own_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (story, setting) in [
            ("default", "TextInput::new("),
            ("multiple-sheets", ".return_focus(self.more_opener.clone())"),
            ("with-menu-showcase", "menu_rows("),
        ] {
            let snippet = source("sheet", Some(story)).unwrap();
            assert!(
                entries.insert(snippet.entry),
                "duplicate example for {story}"
            );
            assert!(snippet.entry.contains(setting), "{story} missing {setting}");
        }
        assert_eq!(entries.len(), sections::examples("sheet").len());
    }

    #[test]
    fn alert_examples_show_the_selected_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("alert") {
            let snippet = source("alert", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            assert_ne!(snippet.entry, snippet.text);
            if story.id == "content-width" {
                assert!(snippet.entry.contains("TextArea::new"));
                assert!(snippet.entry.contains("set_value"));
            }
        }
    }

    #[test]
    fn avatar_stack_examples_show_their_counts_and_badges() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("avatar_stack") {
            let snippet = source("avatar_stack", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            assert!(snippet.entry.contains("AvatarStack::from_avatars"));
            let setting = match story.id {
                "default" => "portraits(22, cx)",
                "single-item" => "portraits(1, cx)",
                "more-button" => "portraits(6, cx)",
                "total" => ".total(12)",
                "more-button-omit" => ".max(3)",
                "custom-more-button" => ".render_more(",
                _ => panic!("missing avatar stack example {}", story.id),
            };
            assert!(snippet.entry.contains(setting), "{}", story.id);
        }
    }

    #[test]
    fn avatar_stories_show_their_own_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("avatar") {
            let snippet = source("avatar", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            let setting = match story.id {
                "image" => "Avatar::img_url(STORY_IMAGE)",
                "image-src-set" => ".source_set([(2.0, STORY_IMAGE)])",
                "image-fallback" => ".fallback_image(STORY_IMAGE)",
                "icon" => "IconName::FaceRobot",
                "text" => r#"Avatar::text("UI")"#,
                "text-initials" => r#"Avatar::text("Charles Darwin")"#,
                "with-border" => ".border_color(",
                "avatar-showcase" => "AvatarSize::ALL",
                _ => panic!("missing avatar example {}", story.id),
            };
            assert!(snippet.entry.contains(setting), "{}", story.id);
            assert!(snippet.entry.contains(".accessible_image("));
        }
    }

    #[test]
    fn user_label_stories_show_their_own_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("user_label") {
            let snippet = source("user_label", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            let setting = match story.id {
                "default" => ".description(EMAIL)",
                "image" => ".avatar_url(STORY_IMAGE)",
                "email" => "UserLabelType::Email",
                "empty" => "UserLabelType::Empty",
                "long-text" => "PERSON.repeat(100)",
                "clickable" => ".on_click(",
                "closable" => ".on_close_click(",
                "user-label-showcase" => "UserLabelSize::ALL",
                _ => panic!("missing user label example {}", story.id),
            };
            assert!(snippet.entry.contains(setting), "{}", story.id);
        }
    }

    #[test]
    fn menu_stories_show_their_own_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("menu") {
            let snippet = source("menu", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            let setting = match story.id {
                "default" => "MenuItemTheme::Danger",
                "icon-story" => ".icon(IconName::Copy)",
                "full-featured" => ".menu(story_full_menu(",
                "context" => ".anchor_to(anchor)",
                "inside-sheet" => "Sheet::new(",
                "selection" => ".on_select(",
                "links" => "IconName::LogoTelegram",
                "inside-popup" => "Popup::new(",
                "inside-modal" => "Modal::new(",
                _ => panic!("missing menu example {}", story.id),
            };
            assert!(snippet.entry.contains(setting), "{}", story.id);
        }
    }

    #[test]
    fn pagination_stories_show_each_live_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("pagination") {
            let snippet = source("pagination", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            assert!(snippet.entry.contains("Pagination::new("));
            let setting = match story.id {
                "default" => ".page_size_options([20, 50, 100])",
                "total-unknown" => ".total_unknown()",
                "compact" => ".compact(true)",
                "hide-pages" => ".show_pages(false)",
                "pages-set" => ".total(total)",
                "view" => "PaginationView::Clear",
                "with-custom-component" => ".total(1000)",
                "with-anchor-component" => "reload_on_change: true",
                _ => panic!("missing pagination example {}", story.id),
            };
            assert!(snippet.entry.contains(setting), "{}", story.id);
        }
    }

    #[test]
    fn clipboard_stories_show_the_active_button_configuration() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("clipboard_button") {
            let snippet = source("clipboard_button", Some(story.id)).unwrap();
            assert!(lines.insert(snippet.line), "{}", story.id);
            assert!(snippet.entry.contains("ClipboardButton::new("));
            assert!(snippet.entry.contains(".automatic_feedback()"));
            assert!(!snippet.entry.contains("match id"));
            match story.id {
                "default" => assert!(!snippet.entry.contains(".size(")),
                "size" => {
                    for size in ["Xs", "S", "M", "L", "Xl"] {
                        assert!(snippet.entry.contains(&format!("ButtonSize::{size}")));
                    }
                }
                "with-custom-icon-position" => {
                    assert!(
                        snippet
                            .entry
                            .contains(".icon_position(ClipboardIconPosition::End)")
                    );
                    assert!(snippet.entry.contains("IconName::Gear"));
                }
                _ => panic!("missing clipboard example {}", story.id),
            }
        }
    }

    #[test]
    fn popup_stories_show_their_anchor_configuration() {
        for (story, setting) in [
            ("default", ".on_dismiss("),
            ("placement", "PopupPlacement::ALL"),
            ("position", ".anchor_to("),
        ] {
            let entry = source("popup", Some(story)).unwrap().entry;
            assert!(entry.contains("Popup::new(") && entry.contains(setting));
            assert!(!entry.contains("match id"));
        }
    }

    #[test]
    fn stepper_stories_show_their_own_settings() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "Step 4 with very long title"),
            ("view", "StepperView::Error"),
            ("size", "StepperSize::ALL"),
            ("disabled", ".disabled(true)"),
            ("custom-icons", "IconName::Gear"),
            ("custom-separator", ".separator_text("),
            ("interactive-showcase", ".on_change("),
            ("with-floating-elements", ".tooltip("),
        ] {
            let entry = source("stepper", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(
                entry.contains("Stepper::new(") && entry.contains(setting),
                "{id}"
            );
        }
        assert_eq!(entries.len(), sections::examples("stepper").len());
    }

    #[test]
    fn breadcrumb_stories_show_the_selected_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "location_items()"),
            ("events", ".on_action("),
            ("links", ".href(url)"),
            ("landmarks", ".accessibility_label("),
            ("root-context", ".show_root(true)"),
            ("separator", ".separator(separator)"),
            ("with-icons", ".icon(icon)"),
            ("disabled-items", ".disabled("),
            ("end-content", ".end_content("),
            ("client-navigation", "Dialog::new("),
            ("mutable-content", "mutable_control("),
        ] {
            let entry = source("breadcrumbs", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(entry.contains(setting), "{id}");
        }
        assert_eq!(entries.len(), sections::examples("breadcrumbs").len());
    }

    #[test]
    fn accordion_stories_show_the_selected_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "Accordion header 1"),
            ("playground", "Save Settings"),
            ("disabled", ".disabled(true)"),
            ("size", "AccordionSize::Xl"),
            ("multiple", ".multiple(true)"),
            ("view", "AccordionView::TopBottom"),
            ("with-custom-summary", ".custom_summary("),
        ] {
            let entry = source("accordion", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(entry.contains(setting), "{id}");
        }
        assert_eq!(entries.len(), sections::examples("accordion").len());
    }

    #[test]
    fn disclosure_stories_show_the_selected_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", ".summary("),
            ("size", ".size(size)"),
            ("arrow-position", ".arrow_position(position)"),
            ("custom", ".summary_button("),
        ] {
            let entry = source("disclosure", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(entry.contains(setting), "{id}");
        }
        assert_eq!(entries.len(), sections::examples("disclosure").len());
    }

    #[test]
    fn card_stories_show_the_selected_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "Content"),
            ("size", "CardSize::L"),
            ("theme", ".theme(theme)"),
            ("view", "CardView::Raised"),
            ("action-type", "CardType::Action"),
            ("selection-type", ".selected("),
            ("custom", ".rounded_tl("),
        ] {
            let entry = source("card", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(entry.contains(setting), "{id}");
        }
        assert_eq!(entries.len(), sections::examples("card").len());
    }

    #[test]
    fn loading_stories_show_the_selected_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (section, id, setting) in [
            ("loader", "default", "Loader::new("),
            ("loader", "size", "LoaderSize::ALL"),
            ("spin", "default", "Spin::new("),
            ("spin", "size", "SpinSize::ALL"),
            ("spin", "custom", ".color("),
            ("skeleton", "default", ".height(30.0)"),
            (
                "skeleton",
                "animations-gradient",
                ".animation(SkeletonAnimation::Gradient)",
            ),
            (
                "skeleton",
                "animations-pulse",
                ".animation(SkeletonAnimation::Pulse)",
            ),
            (
                "skeleton",
                "animations-none",
                ".animation(SkeletonAnimation::None)",
            ),
            ("skeleton", "sizes", "SkeletonSize::ALL"),
            ("skeleton", "text-shape", "TEXT_VARIANTS"),
            ("skeleton", "skeleton-showcase-story", "person_card("),
        ] {
            let entry = source(section, Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(entry.contains(setting), "{section}/{id}");
        }
        let total: usize = ["loader", "spin", "skeleton"]
            .iter()
            .map(|section| sections::examples(section).len())
            .sum();
        assert_eq!(entries.len(), total);
    }

    #[test]
    fn palette_examples_show_each_grid_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "emoji_options(0)"),
            ("single-select", ".multiple(false)"),
            ("disabled", "emoji_options(5)"),
            ("sizes", ".size(size)"),
            ("columns", ".columns(columns)"),
            ("icons", "icon_options()"),
            ("alphabet", "alphabet_options()"),
        ] {
            let entry = source("palette", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(
                entry.contains("Palette::new(")
                    && entry.contains(".accessibility_label(")
                    && entry.contains(setting),
                "{id}"
            );
        }
        assert_eq!(entries.len(), sections::examples("palette").len());
    }

    #[test]
    fn progress_examples_show_the_selected_bar_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (id, setting) in [
            ("default", "progress-story-default"),
            ("theme", "ProgressTheme::ALL"),
            ("custom", ".track_color("),
            ("stack", ".stack("),
            ("size", ".size("),
            ("animation", "value == 100"),
            ("color-stops", ".color_stops("),
        ] {
            let entry = source("progress", Some(id)).unwrap().entry;
            assert!(entries.insert(entry));
            assert!(
                entry.contains("Progress::new(") && entry.contains(setting),
                "{id}"
            );
        }
        assert_eq!(entries.len(), sections::examples("progress").len());
    }

    #[test]
    fn popover_story_sources_show_their_own_settings() {
        let mut entries = std::collections::HashSet::new();
        for (id, settings) in [
            ("default", ["Popover::new(", "PopoverTrigger::All"]),
            ("delay", [".open_delay(", ".close_delay("]),
            (
                "only-click",
                ["PopoverTrigger::Click", ".click_after_release()"],
            ),
            ("disabled", ["story_popover(", ".disabled(true)"]),
            (
                "safe-polygon",
                [".gap(px(50.0))", ".enable_safe_polygon(true)"],
            ),
            ("focus-management", [".modal(modal)", ".initial_focus("]),
        ] {
            let entry = source("popover", Some(id)).unwrap().entry;
            if id == "default" {
                assert!(entry.contains(".trigger_button(Button::new("));
            }
            assert!(entries.insert(entry));
            for setting in settings {
                assert!(entry.contains(setting), "{id} missing {setting}");
            }
        }
        assert_eq!(entries.len(), sections::examples("popover").len());
    }

    #[test]
    fn tooltip_examples_show_the_active_trigger() {
        for section in ["tooltip", "action_tooltip"] {
            let mut snippets = std::collections::HashSet::new();
            for example in sections::examples(section) {
                let entry = source(section, Some(example.id)).unwrap().entry;
                assert!(snippets.insert(entry));
                assert!(entry.contains(".trigger(") && !entry.contains("match id"));
                let setting = match example.id {
                    "default" => "default_tooltip(",
                    "delay" => {
                        assert!(entry.contains(".close_delay("));
                        ".open_delay("
                    }
                    "delay-group" => ".delay_group(",
                    "only-focus" => ".focus_only(true)",
                    "disabled" => ".disabled(true)",
                    "long-text" => "Tooltip::new(LONG_CONTENT)",
                    "hotkey" => r#".hotkey("mod+s")"#,
                    "description" => ".description(",
                    "toolbar" => {
                        assert!(entry.contains(".hotkey("));
                        ".delay_group("
                    }
                    _ => panic!("missing tooltip example {}", example.id),
                };
                assert!(
                    entry.contains(setting),
                    "{section} {} missing {setting}",
                    example.id
                );
            }
        }
    }

    #[test]
    fn drawer_examples_show_their_own_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (story, setting) in [
            ("default", "Drawer::new("),
            ("disable-transition", ".disable_transition("),
            ("disable-portal", ".container("),
            ("hide-veil", ".hide_veil("),
            ("resizable", ".on_resize("),
            ("content-overflow", ".scrollable(true)"),
            ("initial-auto-focus", ".initial_focus("),
        ] {
            let snippet = source("drawer", Some(story)).unwrap();
            assert!(
                entries.insert(snippet.entry),
                "duplicate example for {story}"
            );
            assert!(snippet.entry.contains(setting), "{story} missing {setting}");
        }
        assert_eq!(entries.len(), sections::examples("drawer").len());
    }

    #[test]
    fn suggest_examples_show_their_own_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (story, setting) in [
            ("default", "fn default_field("),
            ("sizes", ".size("),
            ("popup-width", ".popup_width("),
            ("disabled", ".disabled("),
            ("with-clear-button", ".clearable("),
            ("with-loading", ".loading("),
            ("loading-states", ".loading("),
            ("custom-popup-content", ".render_popup("),
            ("virtualized", ".virtualization("),
            ("long-options", "reply_options("),
            ("custom-input", ".render_control("),
        ] {
            let snippet = source("suggest", Some(story)).unwrap();
            assert!(
                entries.insert(snippet.entry),
                "duplicate example for {story}"
            );
            assert!(snippet.entry.contains(setting), "{story} missing {setting}");
        }
        assert_eq!(entries.len(), sections::examples("suggest").len());
    }

    #[test]
    fn select_stories_have_distinct_rust_examples() {
        let mut entries = std::collections::HashSet::new();
        for story in sections::examples("select") {
            let snippet = source("select", Some(story.id)).unwrap();
            assert!(
                entries.insert(snippet.entry),
                "duplicate example for {}",
                story.id
            );
            assert_ne!(snippet.entry, snippet.text);
            assert!(!snippet.entry.contains("match id {"));
        }
    }

    #[test]
    fn list_examples_show_their_own_configuration() {
        let mut entries = std::collections::HashSet::new();
        for (story, setting) in [
            ("default", "List::new"),
            ("sizes", "ListSize::ALL"),
            ("sections", ".section("),
            ("actions", ".on_click("),
            ("item-content", ".content("),
            ("item-slots", ".end_content("),
            ("custom-markup", ".render_row("),
            ("links", "cx.open_url"),
            ("single-selection", "ListSelectionMode::Single"),
            ("multiple-selection", ".on_selected_update("),
            ("controlled-activation", ".on_active_change("),
            ("virtualized", ".virtualization("),
            ("interactive-rows", ".end_cell("),
            ("focus-owner", "TextInput::new"),
        ] {
            let snippet = source("list", Some(story)).unwrap();
            assert!(entries.insert(snippet.entry), "{story}");
            assert!(snippet.entry.contains(setting), "{story}");
            assert_ne!(snippet.entry, snippet.text);
        }
    }

    #[test]
    fn column_settings_examples_show_the_selected_feature() {
        let cases = [
            ("default", "TableColumnSetup::new"),
            ("sortable", ".sortable(true)"),
            ("with-sticky-columns", "TableColumnSticky::End"),
            ("with-status", ".show_status(true)"),
            ("immediate-mode", ".hide_apply_button(true)"),
            ("disabled", ".disabled(true)"),
            ("with-custom-switcher", ".switcher("),
            ("popup-width", "TableColumnSetupWidth::Fit"),
            ("with-complex-titles", ".render_title("),
            ("playground", "TableColumnSetupWidth::Fixed(px(280.0))"),
        ];
        assert_eq!(cases.len(), sections::examples("table_column_setup").len());
        let mut entries = std::collections::HashSet::new();
        for (story, feature) in cases {
            let example = source("table_column_setup", Some(story)).unwrap();
            assert_ne!(example.entry, example.text);
            assert!(entries.insert(example.entry), "{story}");
            assert!(example.entry.contains(feature), "{story}");
        }
    }

    #[test]
    fn tab_examples_show_their_own_configuration() {
        let cases = [
            ("default", "Tabs::new"),
            ("activate-on-focus", ".activate_on_focus(true)"),
            ("icon", "IconName::Flame"),
            ("counter", "counter_value"),
            ("label", "LabelTheme::Danger"),
            ("custom-width", ".width(px(50.0))"),
            ("custom-children", "RichTabTitle"),
            ("tooltip-wrap", ".tooltip("),
            ("custom-component", "CustomComponent"),
            ("link", "cx.open_url"),
            ("panels", "tab panel"),
            ("content-overflow", "TabsOverflow::Scroll"),
        ];
        assert_eq!(cases.len(), sections::examples("tabs").len());
        for (story, setting) in cases {
            let example = source("tabs", Some(story)).unwrap();
            assert!(example.entry.contains(setting), "{story}");
            assert_ne!(example.entry, example.text);
        }
    }

    #[test]
    fn native_sections_and_pinned_routes_have_rust_source() {
        let sections = sections::all();
        for section in sections {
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
            ("slider", Some("default"), "slider.rs", "fn default_slider("),
            (
                "slider",
                Some("showcase"),
                "slider.rs",
                "fn showcase_slider(",
            ),
            (
                "list_item_view",
                Some("slots"),
                "list_item_view.rs",
                "fn slots(",
            ),
            ("sheet", Some("default"), "sheet.rs", "fn default_sheet("),
            (
                "list",
                Some("drag-and-drop"),
                "list_drag_stories.rs",
                "fn sortable(",
            ),
            ("list", Some("default"), "list_stories.rs", "fn languages("),
            (
                "typography",
                Some("variants"),
                "typography_stories.rs",
                "fn render(",
            ),
            (
                "select",
                Some("default"),
                "select_stories.rs",
                "fn default_select(",
            ),
            (
                "text_input",
                Some("default"),
                "text_entry_stories.rs",
                "fn default_input(",
            ),
            ("text_input", None, "text_input.rs", "fn render("),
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
    fn section_examples_include_component_construction() {
        for (section, builder) in [
            ("avatar_stack", "AvatarStack::new"),
            ("colors", "SegmentedRadioGroup::new"),
            ("color_picker", "ColorPicker::new"),
            ("copy_to_clipboard", ".copy("),
            ("file_drop_zone", "FileDropZone::new"),
            ("file_preview", "FilePreview::new"),
            ("list", "List::new"),
            ("menu", "Menu::new"),
            ("pin_input", "PinInput::new"),
            ("popup", "Popup::new"),
            ("portal", "Portal::new"),
            ("select", "Select::new"),
            ("sheet", "Sheet::new"),
            ("slider", "Slider::new"),
            ("table", "Table::new"),
            ("tabs", "Tabs::new"),
            ("text_input", "TextInput::new"),
            ("theme_provider", "ThemeProvider::new"),
            ("toc", "Toc::new"),
            ("typography", "Text::new"),
            ("user_label", "UserLabel::new"),
            ("virtualizer", "Virtualizer::with_shared_rows"),
        ] {
            let example = source(section, None).unwrap();
            assert_ne!(example.entry, example.text);
            assert!(example.entry.contains(builder), "{section} needs {builder}");
        }
    }

    #[test]
    fn indicator_examples_copy_only_the_selected_variant() {
        for (section, builder) in [
            ("checkbox", "Checkbox::new"),
            ("radio", "Radio::new"),
            ("radio_group", "RadioGroup::new"),
            ("segmented_radio_group", "SegmentedRadioGroup::new"),
            ("switch", "Switch::new"),
        ] {
            let section = sections::all()
                .iter()
                .find(|item| item.id == section)
                .unwrap();
            for example in section.examples() {
                let source = source(section.id, Some(example.id)).unwrap();
                assert!(
                    source.entry.contains(builder),
                    "{}/{}",
                    section.id,
                    example.id
                );
                if section.id.ends_with("_group") {
                    assert!(
                        source.entry.contains("GroupOption::new"),
                        "{}",
                        source.entry
                    );
                }
                assert!(!source.entry.contains("match id"));
                assert_ne!(source.entry, source.text);
                let expected = match example.id {
                    "default" if section.id.ends_with("_group") => ".default_value(",
                    "direction" => ".vertical()",
                    "icons" => ".icon(",
                    "with-tooltip" => ".tooltip(",
                    "default" => ".label(",
                    "checked" => ".checked(true)",
                    "indeterminate" => ".indeterminate(true)",
                    "disabled" => ".disabled(true)",
                    "loading" => ".loading(true)",
                    "size" => ".size(size)",
                    "showcase-story" => "fn showcase(",
                    id => panic!("{id}"),
                };
                assert!(source.entry.contains(expected), "{}", source.entry);
            }
        }
    }

    #[test]
    fn pin_stories_show_their_own_cells_and_settings() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("pin_input") {
            let source = source("pin_input", Some(story.id)).unwrap();
            assert!(lines.insert(source.line), "{}", story.id);
            let setting = match story.id {
                "default" => "PinInput::new",
                "length" => ".length(6)",
                "size" => ".size(size)",
                "type" => ".input_type(kind)",
                "initial-value" => ".default_value(",
                "disabled" => ".disabled(true)",
                "placeholder" => ".placeholder(",
                "mask" => ".mask(true)",
                "invalid" => ".invalid(true)",
                "invalid-message" => ".error(",
                "with-note" => ".hint(",
                "responsive" => ".responsive(true)",
                "with-label" => ".focus_handle(",
                id => panic!("{id}"),
            };
            assert!(
                source.entry.contains("PinInput::new") && source.entry.contains(setting),
                "{}",
                story.id
            );
        }
    }

    #[test]
    fn number_input_stories_show_their_own_settings() {
        let mut lines = std::collections::HashSet::new();
        for story in sections::examples("number_input") {
            let source = source("number_input", Some(story.id)).unwrap();
            assert!(lines.insert(source.line), "{}", story.id);
            let setting = match story.id {
                "default" => ".accessibility_label(",
                "behaviour" => ".on_change(",
                "sizes" => ".size(TextInputSize::Xl)",
                "errors" => ".error_inside(true)",
                "view" => ".view(TextInputView::Clear)",
                "controls" => ".hidden_controls(true)",
                "additional-content" => ".start_content(",
                "step" => ".shift_multiplier(50.0)",
                "min-max" => ".min(-10.25)",
                "text-hints" => ".hint(",
                id => panic!("{id}"),
            };
            assert!(
                source.entry.contains("NumberInput::new") && source.entry.contains(setting),
                "{}",
                story.id
            );
        }
    }

    #[test]
    fn button_stories_show_their_own_builders() {
        let mut lines = std::collections::HashSet::new();
        for story in crate::sections::examples("button") {
            let source = source("button", Some(story.id)).unwrap();
            assert!(lines.insert(source.line), "{}", story.id);
            let setting = match story.id {
                "default" => ".on_click(",
                "view" => ".view(view)",
                "size" => ".size(size)",
                "icon" => ".start_icon(",
                "disabled" => ".disabled(true)",
                "selected" => ".selected(true)",
                "loading" => ".loading(true)",
                "width" => ".width(ButtonWidth::Max)",
                "pin" => "ButtonPin::CircleCircle",
                "link" => ".href(",
                "inside-text" => ".accessibility_label(",
                "custom" => ".style_overrides(",
                id => panic!("{id}"),
            };
            assert!(source.entry.contains(setting), "{}", story.id);
        }
    }

    #[test]
    fn editor_examples_show_state_initialization() {
        for (section, id, builder) in [
            ("text_input", "default", "TextInput::new"),
            ("text_area", "default", "TextArea::new"),
            ("text_area", "inside-disclosure", "Disclosure::new"),
            ("password_input", "default", "PasswordInput::new"),
            (
                "password_input",
                "with-generate-random-value",
                ".set_value(",
            ),
        ] {
            let source = source(section, Some(id)).unwrap();
            assert!(
                source.entry.contains("TextInputState::keyed") && source.entry.contains(builder),
                "{section}/{id}"
            );
            assert!(!source.entry.contains("match id"));
        }
    }

    #[test]
    fn stateful_stories_show_the_component_builders() {
        for (section, example, builder) in [
            ("slider", "default", "Slider::new"),
            ("slider", "showcase", ".snap_to_marks(true)"),
            ("button", "default", "Button::new"),
            ("button", "loading", ".loading("),
            ("dialog", "default", "Dialog::new"),
            ("dialog", "showcase", "Dialog::new"),
            ("drawer", "default", "Drawer::new"),
            ("modal", "default", "Modal::new"),
            ("list", "default", "List::new"),
            ("list", "drag-and-drop", "List::new"),
            ("list", "drag-and-drop-virtualized", ".virtualization("),
            ("list", "drag-and-drop-custom-row", ".render_row("),
            ("list", "drag-and-drop-in-sheet", "Sheet::new"),
            (
                "list",
                "drag-and-drop-in-sheet-virtualized",
                ".return_focus(",
            ),
            ("link", "playground", "Tooltip::new"),
            ("link", "default", "Link::new"),
            ("link", "view", ".view(view)"),
            ("link", "showcase", "Link::new"),
            ("select", "simple", ".placeholder("),
            ("select", "with-groups", "SelectGroup::new"),
            ("select", "with-disabled-options", ".disabled("),
            ("select", "with-selection-summary", "All ticket types"),
            ("select", "with-virtualized-list", ".virtualization("),
            ("select", "with-custom-popup", ".render_popup("),
            (
                "select",
                "with-outside-error",
                "SelectErrorPlacement::Outside",
            ),
            (
                "select",
                "with-inside-error",
                "SelectErrorPlacement::Inside",
            ),
            ("select", "with-counter", ".has_counter(true)"),
            ("select", "with-custom-counter", ".render_counter("),
            (
                "select",
                "with-user-control-and-native-custom-icon",
                ".clear_icon(",
            ),
            (
                "select",
                "with-user-control-and-custom-placement",
                ".placement(",
            ),
            ("select", "popup-width", ".match_popup_width()"),
            ("select", "form", "Select::new"),
            ("select", "with-action-buttons", ".render_popup("),
            ("select", "with-user-selected-options", ".render_selection("),
            ("select", "with-custom-filter-section", ".filter_option("),
            ("text", "default", "TextVariant::Display1"),
            ("text", "using-text-utilities", ".inherit_typography()"),
            ("text", "ellipsis", ".line_clamp(3)"),
            ("text", "word-break", "TextWordBreak::BreakAll"),
            ("text", "label-with-controlled-focus", ".focus(window, cx)"),
            ("text", "with-custom-element-render", ".label_variant("),
            ("table", "default", "Table::new"),
            ("table", "empty-custom", ".empty_label("),
            ("table", "on-row-click", ".on_row_click("),
            ("table", "row-interactive", ".interactive(true)"),
            ("table", "adaptive", ".min_width("),
            ("table", "hoc-with-table-actions", "action_control("),
            ("table", "hoc-with-table-copy", "copy_cell("),
            ("table", "hoc-with-table-selection", "Checkbox::new"),
            ("table", "hoc-with-table-sorting", "sort_header("),
            ("table", "hoc-with-table-settings", "TableColumnSetup::new"),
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

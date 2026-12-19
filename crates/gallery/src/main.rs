//! Gravity UI for GPUI — component gallery / live playground.
//!
//! ```text
//! cargo run -p gravity-uikit-gallery
//! cargo run -p gravity-uikit-gallery -- --section button --theme dark
//! cargo run -p gravity-uikit-gallery -- --section alert --theme light --bare --size 900x700
//! cargo run -p gravity-uikit-gallery -- --list
//! ```
//!
//! With no `--section` the gallery shows a sidebar with every section (grouped like the Gravity
//! Storybook) and renders the selected one. `--section` renders a single section, optionally
//! `--bare` (no headers), which is what `scripts/capture.sh` uses for visual regression shots.

mod component_docs;
mod imported_theme;
mod navigation;
mod rust_example_dialog;
mod rust_examples;
mod sections;
mod theme_control;
mod viewport;
mod window_lifecycle;

use std::borrow::Cow;
use std::collections::HashSet;

use gpui::{
    App, AssetSource, Context, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton, Pixels,
    ScrollHandle, SharedString, Subscription, Window, WindowBounds, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::keyboard_focus_ring;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Drawer, DrawerPlacement, ScrollContainerState, TextInputState, Tooltip,
    focused_scroll_panel_on_key,
};

const GALLERY_LOGO: &str = "gravity-logo.svg";
const SIDEBAR_WIDTH: f32 = 300.0;
const TITLEBAR_HEIGHT: f32 = 44.0;
const COMPACT_TOOLBAR_HEIGHT: f32 = 40.0;
const FOUNDATIONS: &str = "Foundations";

struct GalleryAssets;

impl AssetSource for GalleryAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == GALLERY_LOGO {
            return Ok(Some(Cow::Borrowed(include_bytes!("gravity-logo.svg"))));
        }
        gravity_uikit::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        gravity_uikit::Assets.list(path)
    }
}

/// Whether this launch should stay out of the user's way: windows open without taking focus and
/// the app never activates itself.
///
/// `GRAVITY_NO_FOCUS=1` (used by every capture/dev script) or `--no-focus` makes the gallery
/// render and remain scriptable while you keep working in another app. `GRAVITY_NO_FOCUS=0`
/// forces the normal foreground behaviour.
fn launches_in_background() -> bool {
    if std::env::var("GRAVITY_FOCUS")
        .map(|value| value != "0")
        .unwrap_or(false)
    {
        return false;
    }
    if std::env::var("GRAVITY_NO_FOCUS")
        .map(|value| value != "0")
        .unwrap_or(false)
        || std::env::var_os("GN_NO_FOCUS").is_some_and(|value| value != "0")
        || std::env::var_os("GRAVITY_BACKGROUND").is_some()
    {
        return true;
    }
    // Development launches should not yank focus; release builds behave like a normal app.
    cfg!(debug_assertions)
}

/// Switch the macOS application activation policy.
///
/// A `Regular` app is activated whenever one of its windows is ordered front, even when the
/// window is created with `focus: false` — scripted launches would steal focus. In background
/// mode the app runs as an `Accessory`: its windows still render and can be captured, but the
/// previously frontmost application keeps focus.
#[cfg(target_os = "macos")]
fn set_activation_policy(background: bool) {
    use cocoa::appkit::{NSApplication, NSApplicationActivationPolicy};
    use cocoa::base::nil;
    unsafe {
        let app = NSApplication::sharedApplication(nil);
        let policy = if background {
            NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory
        } else {
            NSApplicationActivationPolicy::NSApplicationActivationPolicyRegular
        };
        app.setActivationPolicy_(policy);
    }
}

#[cfg(not(target_os = "macos"))]
fn set_activation_policy(_background: bool) {}

#[derive(Clone, Debug, Default)]
struct Options {
    section: Option<String>,
    example: Option<String>,
    route: Option<component_docs::GalleryRoute>,
    theme: Option<ThemeMode>,
    direction: Direction,
    mobile: bool,
    width: f32,
    height: f32,
    title: String,
    bare: bool,
    render: Option<std::path::PathBuf>,
}

impl Options {
    fn parse() -> Self {
        let mut options = Self {
            width: 1280.0,
            height: 860.0,
            title: "Gravity UI Gallery".to_string(),
            ..Default::default()
        };
        let mut storybook_path = None;
        let mut explicit_theme = false;
        let mut explicit_direction = false;
        let mut explicit_platform = false;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--section" => options.section = args.next(),
                "--example" => {
                    options.example = Some(args.next().unwrap_or_else(|| {
                        eprintln!("--example requires an example ID");
                        std::process::exit(2);
                    }));
                }
                "--path" => {
                    storybook_path = Some(args.next().unwrap_or_else(|| {
                        eprintln!("--path requires a Storybook path or URL");
                        std::process::exit(2);
                    }));
                }
                "--theme" => {
                    options.theme = args.next().as_deref().and_then(theme_control::preference);
                    explicit_theme = true;
                }
                "--direction" => {
                    options.direction = args
                        .next()
                        .as_deref()
                        .and_then(theme_control::direction)
                        .unwrap_or_else(|| {
                            eprintln!("--direction requires ltr or rtl");
                            std::process::exit(2);
                        });
                    explicit_direction = true;
                }
                "--platform" => {
                    options.mobile = args
                        .next()
                        .as_deref()
                        .and_then(theme_control::platform)
                        .unwrap_or_else(|| {
                            eprintln!("--platform requires desktop or mobile");
                            std::process::exit(2);
                        });
                    explicit_platform = true;
                }
                "--size" => {
                    if let Some(value) = args.next() {
                        if let Some((width, height)) = value.split_once('x') {
                            options.width = width.parse().unwrap_or(1280.0);
                            options.height = height.parse().unwrap_or(860.0);
                        }
                    }
                }
                "--title" => {
                    if let Some(value) = args.next() {
                        options.title = value;
                    }
                }
                "--render" => {
                    if !cfg!(feature = "native-capture") {
                        eprintln!("--render requires --features native-capture");
                        std::process::exit(2);
                    }
                    let Some(path) = args.next().filter(|path| path.ends_with(".png")) else {
                        eprintln!("--render requires a .png output path");
                        std::process::exit(2);
                    };
                    options.render = Some(path.into());
                }
                "--bare" => options.bare = true,
                "--no-focus" => {
                    // SAFETY: single-threaded argument parsing, before any other thread exists.
                    unsafe { std::env::set_var("GRAVITY_NO_FOCUS", "1") };
                }
                "--focus" => {
                    // SAFETY: single-threaded argument parsing, before any other thread exists.
                    unsafe { std::env::set_var("GRAVITY_FOCUS", "1") };
                }
                "--list" => {
                    for section in sections::all() {
                        println!("{}", section.id);
                    }
                    std::process::exit(0);
                }
                other => eprintln!("unknown argument: {other}"),
            }
        }
        if let Some(path) = storybook_path {
            if options.section.is_some() || options.example.is_some() || options.bare {
                eprintln!("--path cannot be combined with --section, --example, or --bare");
                std::process::exit(2);
            }
            options.route = Some(component_docs::storybook_path(&path).unwrap_or_else(|| {
                eprintln!("Unknown Storybook path {path:?}");
                std::process::exit(2);
            }));
            let globals =
                component_docs::storybook_query_value(&path, "globals").unwrap_or_default();
            for (key, value) in globals.split(';').filter_map(|entry| entry.split_once(':')) {
                match key {
                    "theme" if !explicit_theme => {
                        options.theme = theme_control::preference(value).or(options.theme);
                    }
                    "direction" if !explicit_direction => {
                        options.direction =
                            theme_control::direction(value).unwrap_or(options.direction);
                    }
                    "platform" if !explicit_platform => {
                        options.mobile = theme_control::platform(value).unwrap_or(options.mobile);
                    }
                    _ => {}
                }
            }
        }
        if options.example.is_some() && options.section.is_none() {
            eprintln!("--example requires --section");
            std::process::exit(2);
        }
        options
    }
}

struct Gallery {
    options: Options,
    selected: &'static str,
    selected_example: Option<&'static str>,
    search: Entity<TextInputState>,
    search_cache: navigation::SearchCache,
    open_groups: HashSet<&'static str>,
    open_examples: HashSet<&'static str>,
    navigation_open: bool,
    preview_full_screen: bool,
    preview_full_screen_focus: FocusHandle,
    story_revision: u64,
    was_compact: bool,
    search_cursor: Option<usize>,
    search_committed: bool,
    recent_sections: Vec<(&'static str, Option<&'static str>)>,
    search_scroll: ScrollHandle,
    search_scrollbar: ScrollContainerState,
    tree_size: Option<gpui::Size<gpui::Pixels>>,
    reveal_selection: bool,
    sidebar_scroll: ScrollHandle,
    sidebar_scrollbar: ScrollContainerState,
    sidebar_size: viewport::SidebarSize,
    sidebar_focus: FocusHandle,
    desktop_sidebar: Entity<DesktopSidebar>,
    show_sidebar_focus: FocusHandle,
    focused_row: Option<navigation::TreeRow>,
    content_scroll: ScrollHandle,
    content_focus: FocusHandle,
    docs_anchor: Option<String>,
    reveal_docs_anchor: bool,
    content_scrollbar: ScrollContainerState,
    theme_editor: imported_theme::ThemeEditor,
    rust_example_dialog: Option<rust_example_dialog::RustExampleDialog>,
    appearance: Option<Subscription>,
    _keyboard: Subscription,
    saved_window_bounds: Option<WindowBounds>,
}

impl Gallery {
    fn new(options: Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = theme_control::apply(options.theme, window, cx);
        let search = cx.new(|cx| TextInputState::new(cx, ""));
        let keyboard = Self::bind_window(window, cx);
        let gallery = cx.entity();
        let desktop_sidebar = cx.new(|cx| {
            cx.observe(&gallery, |_, _, cx| cx.notify()).detach();
            cx.observe(&search, |_, _, cx| cx.notify()).detach();
            DesktopSidebar(gallery.downgrade())
        });
        let mut gallery = Self {
            selected: "overview",
            selected_example: None,
            search,
            search_cache: navigation::SearchCache::default(),
            open_groups: HashSet::from([FOUNDATIONS]),
            open_examples: HashSet::new(),
            navigation_open: false,
            preview_full_screen: false,
            preview_full_screen_focus: cx.focus_handle(),
            story_revision: 0,
            was_compact: false,
            search_cursor: None,
            search_committed: false,
            recent_sections: vec![("overview", None)],
            search_scroll: ScrollHandle::new(),
            search_scrollbar: ScrollContainerState::default(),
            tree_size: None,
            reveal_selection: false,
            sidebar_scroll: ScrollHandle::new(),
            sidebar_scrollbar: ScrollContainerState::default(),
            sidebar_size: viewport::SidebarSize::default(),
            sidebar_focus: cx.focus_handle(),
            desktop_sidebar,
            show_sidebar_focus: cx.focus_handle(),
            focused_row: None,
            content_scroll: ScrollHandle::new(),
            content_focus: cx.focus_handle(),
            docs_anchor: None,
            reveal_docs_anchor: false,
            content_scrollbar: ScrollContainerState::default(),
            theme_editor: imported_theme::ThemeEditor::new(options.bare, cx),
            rust_example_dialog: None,
            appearance,
            _keyboard: keyboard,
            saved_window_bounds: None,
            options,
        };
        if let Some(route) = gallery.options.route.take() {
            route.open(&mut gallery, window, cx);
        }
        gallery
    }

    fn set_docs_anchor(&mut self, anchor: Option<String>) {
        self.reveal_docs_anchor = anchor.is_some();
        self.docs_anchor = anchor;
    }

    fn storybook_link(
        &self,
        mode: ThemeMode,
        link: component_docs::StorybookLink,
    ) -> Option<String> {
        if self.options.bare || self.options.section.is_some() {
            return None;
        }
        let globals =
            theme_control::storybook_globals(mode, self.options.direction, self.options.mobile);
        component_docs::storybook_url(
            self.selected,
            self.selected_example,
            self.docs_anchor.as_deref(),
            &globals,
            link,
        )
    }

    fn bind_window(window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        let gallery = cx.weak_entity();
        let close = gallery.clone();
        window.on_window_should_close(cx, move |window, cx| {
            let _ = close.update(cx, |this, _| this.remember_window_bounds(window));
            true
        });
        let handle = window.window_handle();
        cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == handle {
                let _ = gallery.update(cx, |this, cx| {
                    if this.navigate_by_key(&event.keystroke, window, cx) {
                        cx.stop_propagation();
                    }
                });
            }
        })
    }

    fn remember_window_bounds(&mut self, window: &Window) {
        self.saved_window_bounds = Some(window.window_bounds());
    }

    fn reload_story(&mut self, cx: &mut Context<Self>) {
        self.story_revision += 1;
        cx.notify();
    }

    fn toggle_preview_full_screen(&mut self, cx: &mut Context<Self>) {
        self.preview_full_screen = !self.preview_full_screen;
        self.sidebar_size.finish_drag();
        cx.notify();
    }

    fn toggle_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.preview_full_screen || self.sidebar_size.width(window) == px(0.) {
            self.preview_full_screen = false;
            self.sidebar_size.reopen();
            self.sidebar_focus.focus(window, cx);
        } else {
            self.sidebar_size.collapse();
            if self.sidebar_focus.contains_focused(window, cx) {
                self.show_sidebar_focus.focus(window, cx);
            }
        }
        cx.notify();
    }

    fn titlebar(
        &self,
        desktop: bool,
        compact: bool,
        show_sidebar_button: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let mode = theme.mode;
        let isolation = desktop
            .then(|| self.storybook_link(mode, component_docs::StorybookLink::Isolation))
            .flatten();
        let on_theme_change = cx.listener(|this, preference: &Option<ThemeMode>, window, cx| {
            this.options.theme = *preference;
            this.appearance = theme_control::apply(*preference, window, cx);
            cx.refresh_windows();
        });
        let on_direction_change = cx.listener(|this, direction: &Direction, _, cx| {
            this.options.direction = *direction;
            cx.notify();
        });
        let on_platform_change = cx.listener(|this, mobile: &bool, _, cx| {
            this.options.mobile = *mobile;
            cx.notify();
        });
        h_flex()
            .h(px(TITLEBAR_HEIGHT))
            .flex_shrink_0()
            .items_center()
            .gap(spacing::X1)
            .pr(spacing::X3)
            .border_b_1()
            .border_color(theme.color.line_generic)
            .when(show_sidebar_button, |toolbar| {
                toolbar.child(
                    h_flex().pl(px(84.0)).child(
                        Button::new("gallery-show-sidebar")
                            .when(desktop && !compact, |button| button.label("Show sidebar"))
                            .with_focus_handle(if desktop {
                                self.show_sidebar_focus.clone()
                            } else {
                                self.preview_full_screen_focus.clone()
                            })
                            .accessibility_label("Show sidebar")
                            .start_icon(IconName::LayoutSideContentLeft)
                            .view(ButtonView::Flat)
                            .size(ButtonSize::S)
                            .tooltip(|window, cx| Tooltip::new("Show sidebar").build(window, cx))
                            .on_click(cx.listener(move |this, event, window, cx| {
                                this.preview_full_screen = false;
                                this.sidebar_size.reopen();
                                if desktop && matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                    this.sidebar_focus.focus(window, cx);
                                }
                                cx.notify();
                            })),
                    ),
                )
            })
            .child(
                h_flex()
                    .id("gallery-titlebar")
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .when(!show_sidebar_button, |title| title.pl(px(84.0)))
                    .on_mouse_down(MouseButton::Left, |event, window, _cx| {
                        if event.click_count == 2 {
                            window.titlebar_double_click();
                        } else {
                            window.start_window_move();
                        }
                    })
                    .child(
                        Text::new("Gravity UI for GPUI")
                            .color(TextColor::Secondary)
                            .ellipsis(),
                    ),
            )
            .when(!self.options.bare, |toolbar| {
                toolbar.child(
                    Button::icon(
                        "gallery-reload-story",
                        theme_control::toolbar_icon(IconName::ArrowsRotateRight, theme.mode),
                    )
                    .view(ButtonView::Flat)
                    .size(ButtonSize::M)
                    .accessibility_label("Reload story")
                    .tooltip(|window, cx| Tooltip::new("Reload story").build(window, cx))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.reload_story(cx);
                    })),
                )
            })
            .child(theme_control::control(
                self.options.theme,
                compact,
                move |preference, window, cx| on_theme_change(&preference, window, cx),
                cx,
            ))
            .when(!self.options.bare, |toolbar| {
                toolbar
                    .child(theme_control::direction_control(
                        self.options.direction,
                        compact,
                        move |direction, window, cx| on_direction_change(&direction, window, cx),
                        cx,
                    ))
                    .child(theme_control::platform_control(
                        self.options.mobile,
                        compact,
                        move |mobile, window, cx| on_platform_change(&mobile, window, cx),
                        cx,
                    ))
                    .child(self.import_theme_button(cx))
            })
            .when_some(isolation, |toolbar, url| {
                toolbar.child(
                    Button::icon(
                        "gallery-open-isolation",
                        theme_control::toolbar_icon(IconName::ArrowUpRightFromSquare, mode),
                    )
                    .view(ButtonView::Flat)
                    .size(ButtonSize::S)
                    .accessibility_label("Open in Storybook isolation mode")
                    .tooltip(|window, cx| {
                        Tooltip::new("Open in Storybook isolation mode").build(window, cx)
                    })
                    .on_click(move |_, _, cx| cx.open_url(&url)),
                )
            })
            .when(desktop && !self.options.bare, |toolbar| {
                toolbar.child(self.rust_example_button(cx))
            })
            .when(desktop && !self.options.bare, |toolbar| {
                let (icon, label, view) = if self.preview_full_screen {
                    (
                        IconName::CircleXmark,
                        "Exit full screen",
                        ButtonView::FlatInfo,
                    )
                } else {
                    (
                        IconName::ChevronsExpandUpRight,
                        "Enter full screen",
                        ButtonView::Flat,
                    )
                };
                toolbar.child(
                    Button::icon("gallery-preview-full-screen", icon)
                        .accessibility_label(label)
                        .with_focus_handle(self.preview_full_screen_focus.clone())
                        .view(view)
                        .size(ButtonSize::S)
                        .selected(self.preview_full_screen)
                        .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_preview_full_screen(cx);
                        })),
                )
            })
    }

    fn header(
        &self,
        section: &sections::SectionInfo,
        example: Option<sections::ExampleInfo>,
    ) -> impl IntoElement {
        v_flex()
            .gap(spacing::X2)
            .when(self.options.direction.is_rtl(), Styled::text_right)
            .when(self.options.section.is_none(), |header| {
                header.child(
                    Text::new({
                        let mut path = section.group_path();
                        if let Some(example) = example {
                            path.push_str(" / ");
                            path.push_str(section.title);
                            if let Some(group) = sections::example_group(section.id, example.id) {
                                path.push_str(" / ");
                                path.push_str(group);
                            }
                        }
                        path
                    })
                    .color(TextColor::Secondary),
                )
            })
            .child(
                Text::new(example.map_or(section.title, |example| example.title)).variant(
                    if self.options.section.is_none() {
                        TextVariant::Display3
                    } else {
                        TextVariant::Header2
                    },
                ),
            )
            .when(example.is_none(), |header| {
                header.child(Text::new(section.description).color(TextColor::Secondary))
            })
    }

    fn story(
        &self,
        section: &sections::SectionInfo,
        example: Option<sections::ExampleInfo>,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let docs = (!self.options.bare && self.options.section.is_none() && example.is_none())
            .then(|| component_docs::page(section.id))
            .flatten()
            .map(|blocks| component_docs::Document {
                blocks,
                gallery: cx.weak_entity(),
                scroll: self.content_scroll.clone(),
                anchor: self
                    .reveal_docs_anchor
                    .then(|| self.docs_anchor.clone())
                    .flatten(),
            });
        let is_story_canvas =
            !self.options.bare && self.options.section.is_none() && example.is_some();
        let centered =
            example.is_some_and(|example| sections::example_is_centered(section.id, example.id));
        let canvas_padding = if centered { px(0.0) } else { spacing::X4 };
        let gutter = if is_story_canvas {
            canvas_padding
        } else if self.options.section.is_some() || self.options.bare {
            spacing::X7
        } else if self.compact(window) {
            spacing::X5
        } else {
            spacing::X10
        };
        let story = v_flex()
            .gap(spacing::X5)
            .when(docs.is_none(), |story| {
                story.px(gutter).py(if is_story_canvas {
                    canvas_padding
                } else {
                    spacing::X5
                })
            })
            .when(
                docs.is_none() && !self.options.bare && !is_story_canvas,
                |story| story.child(self.header(section, example)),
            );
        let preview = ThemeProvider::new(self.theme_editor.preview(cx.theme()))
            .id(format!(
                "gallery-{}-story-{}",
                if self.options.mobile {
                    "mobile"
                } else {
                    "desktop"
                },
                self.story_revision,
            ))
            .direction(self.options.direction)
            .mobile(self.options.mobile)
            .child(StoryPreview {
                gallery: self.options.section.is_none().then(|| cx.weak_entity()),
                section: section.id,
                build: section.build,
                example: example.map(|example| example.id),
                docs,
            });
        if centered {
            let chrome = TITLEBAR_HEIGHT
                + if self.compact(window) && !self.preview_full_screen {
                    COMPACT_TOOLBAR_HEIGHT
                } else {
                    0.0
                };
            story
                .min_h((window.viewport_size().height - px(chrome)).max(px(0.0)))
                .child(
                    h_flex()
                        .flex_1()
                        .w_full()
                        .items_center()
                        .justify_center()
                        .child(preview.min_w_0().max_w_full()),
                )
        } else {
            story.child(preview)
        }
    }
}

#[derive(IntoElement)]
struct StoryPreview {
    gallery: Option<gpui::WeakEntity<Gallery>>,
    section: &'static str,
    build: fn(&mut Window, &mut App) -> gpui::AnyElement,
    example: Option<&'static str>,
    docs: Option<component_docs::Document>,
}

impl RenderOnce for StoryPreview {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(docs) = self.docs {
            docs.render(self.section, window, cx).into_any_element()
        } else if let Some(example) = self.example {
            sections::example(self.section, example, window, cx)
        } else {
            if self.section == "overview"
                && let Some(gallery) = self.gallery
            {
                return sections::overview::landing(window, cx, Some(gallery)).into_any_element();
            }
            (self.build)(window, cx)
        }
    }
}

struct PreviewPane(gpui::WeakEntity<Gallery>);

impl Render for PreviewPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.0
            .update(cx, |gallery, cx| gallery.preview_pane(window, cx))
            .unwrap_or_else(|_| gpui::Empty.into_any_element())
    }
}

impl Gallery {
    fn current_story(
        &self,
    ) -> (
        &'static sections::SectionInfo,
        Option<sections::ExampleInfo>,
    ) {
        let id = self.options.section.as_deref().unwrap_or(self.selected);
        let section = sections::all()
            .iter()
            .find(|section| section.id == id)
            .unwrap_or_else(|| {
                eprintln!("unknown section: {id:?}");
                std::process::exit(2)
            });
        let example = self
            .options
            .example
            .as_deref()
            .or(self.selected_example)
            .map(|example| {
                section
                    .examples()
                    .iter()
                    .find(|candidate| candidate.id == example)
                    .copied()
                    .unwrap_or_else(|| {
                        eprintln!("unknown example {example:?} for section {:?}", section.id);
                        std::process::exit(2);
                    })
            });
        (section, example)
    }

    fn cache_preview(&self, window: &Window, cx: &App) -> bool {
        !self.compact(window) && self.search.read(cx).is_focused(window)
    }

    fn preview_pane(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let theme = cx.theme().clone();
        let (section, example) = self.current_story();
        let mut content = v_flex()
            .id("gallery-scroll")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.content_scroll)
            .child(self.story(section, example, window, cx))
            .child(viewport::focus_scroll_marker(
                &self.content_scroll,
                gpui::Axis::Vertical,
            ));
        content.style().restrict_scroll_to_axis = Some(true);
        if self.options.bare {
            content.into_any_element()
        } else {
            let scroll = self.content_scroll.clone();
            let overflow = scroll.max_offset().y > Pixels::ZERO;
            let focus = self.content_focus.clone().tab_stop(overflow);
            let key_focus = focus.clone();
            viewport::scroll_pane(content, &scroll, &self.content_scrollbar, cx)
                .when(self.cache_preview(window, cx), Styled::size_full)
                .id("gallery-preview-pane")
                .track_focus(&focus)
                .when(overflow, |pane| {
                    keyboard_focus_ring(
                        pane.on_key_down(move |event, window, cx| {
                            focused_scroll_panel_on_key(&scroll, &key_focus, event, window, cx)
                        }),
                        &focus,
                        theme.color.line_focus,
                        px(-2.0),
                        window,
                        cx,
                    )
                })
                .into_any_element()
        }
    }
}

struct DesktopSidebar(gpui::WeakEntity<Gallery>);

impl Render for DesktopSidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        sidebar_surface(self.0.clone(), false, cx)
    }
}

fn sidebar_surface(
    gallery: gpui::WeakEntity<Gallery>,
    compact: bool,
    cx: &App,
) -> impl IntoElement + use<> {
    ThemeProvider::new(theme_control::sidebar_theme(cx.theme().mode))
        .size_full()
        .child(SidebarContent { gallery, compact })
}

#[derive(IntoElement)]
struct SidebarContent {
    gallery: gpui::WeakEntity<Gallery>,
    compact: bool,
}

impl RenderOnce for SidebarContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.gallery
            .update(cx, |gallery, cx| {
                gallery.sidebar(self.compact, window, cx).into_any_element()
            })
            .unwrap_or_else(|_| gpui::Empty.into_any_element())
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let compact = self.compact(window);
        if !compact {
            self.navigation_open = false;
        } else if !self.was_compact {
            self.sidebar_size.finish_drag();
            if self.search.read(cx).is_focused(window)
                || self.focused_row.is_some()
                || self.sidebar_focus.is_focused(window)
                || self.show_sidebar_focus.is_focused(window)
            {
                window.blur(cx);
            }
        }
        self.was_compact = compact;
        let owner = cx.weak_entity();
        let pane = window.use_keyed_state("preview-pane", cx, |_, _| PreviewPane(owner));
        let content = gpui::AnyView::from(pane);
        let content = if self.cache_preview(window, cx) {
            let mut frame = gpui::div().flex_1().min_w_0().min_h_0();
            content.cached(frame.style().clone())
        } else {
            content.into_element()
        };
        let desktop = self.options.section.is_none() && !compact;
        let desktop_navigation = desktop && !self.preview_full_screen;
        let sidebar_width = self.sidebar_size.width(window);
        let show_sidebar_button = self.preview_full_screen || (desktop && sidebar_width == px(0.0));
        let mut toolbar_width = window.viewport_size().width;
        if desktop {
            toolbar_width -= px(120.0);
        }
        if show_sidebar_button {
            toolbar_width -= px(120.0);
        }
        let compact_controls =
            compact || (!self.options.bare && toolbar_width < px(navigation::COMPACT_WIDTH));

        v_flex()
            .id("gallery")
            .size_full()
            .bg(theme.color.base_background)
            .text_color(theme.color.text_primary)
            .text_variant(TextVariant::Body1, &theme)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if this.preview_full_screen && key.key == "escape" && !key.modifiers.modified() {
                    this.preview_full_screen = false;
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(self.titlebar(desktop, compact_controls, show_sidebar_button, cx))
            .when(!self.options.bare, |gallery| {
                gallery.child(self.theme_editor_dialog(window, cx))
            })
            .child(
                h_flex()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .when(desktop_navigation && sidebar_width > px(0.0), |layout| {
                        let mut frame = gpui::div().w(sidebar_width).h_full().flex_shrink_0();
                        layout.child(
                            gpui::AnyView::from(self.desktop_sidebar.clone())
                                .cached(frame.style().clone()),
                        )
                    })
                    .child(content)
                    .when(
                        desktop_navigation && (!show_sidebar_button || self.sidebar_size.dragging),
                        |layout| layout.child(self.sidebar_divider(sidebar_width, window, cx)),
                    )
                    .when(desktop_navigation && self.sidebar_size.dragging, |layout| {
                        layout.child(
                            gpui::div()
                                .absolute()
                                .inset_0()
                                .occlude()
                                .cursor(gpui::CursorStyle::ResizeLeftRight),
                        )
                    }),
            )
            .when(compact && !self.preview_full_screen, |gallery| {
                let (section, example) = self.current_story();
                gallery.child(self.compact_toolbar(section, example, window, cx))
            })
            .when(self.options.section.is_none(), |gallery| {
                let close = cx.weak_entity();
                gallery.child(
                    Drawer::new("gallery-narrow-navigation")
                        .accessibility_label("Component navigation")
                        .open(compact && self.navigation_open)
                        .placement(DrawerPlacement::Left)
                        .size(px(SIDEBAR_WIDTH))
                        .initial_focus(self.search.read(cx).focus_handle(cx))
                        .on_close(move |_, cx| {
                            let _ = close.update(cx, |this, cx| {
                                this.navigation_open = false;
                                cx.notify();
                            });
                        })
                        .when(compact, |drawer| {
                            drawer.child(sidebar_surface(cx.weak_entity(), true, cx))
                        }),
                )
            })
            .when_some(self.rust_example_dialog(compact, cx), |gallery, dialog| {
                gallery.child(dialog)
            })
    }
}

fn main() {
    let options = Options::parse();
    let forced_theme = options.theme;
    let background = options.render.is_some() || launches_in_background();
    let application = gpui_platform::application().with_assets(GalleryAssets);
    let gallery = window_lifecycle::GalleryWindow::new(options, background);
    let reopen = gallery.clone();
    application.on_reopen(move |cx| reopen.open(cx));
    application.run(move |cx: &mut App| {
        // Must happen before the first window is ordered front.
        set_activation_policy(background);
        gravity_uikit::init_with_mode(cx, forced_theme.unwrap_or(ThemeMode::Light));
        gravity_uikit::text_input::init(cx);
        window_lifecycle::install_commands(cx);
        window_lifecycle::reopen_on_activation(cx, gallery.clone());
        cx.intercept_keystrokes(|event, window, cx| {
            let key = &event.keystroke;
            let modifiers = key.modifiers;
            if key.key == "tab"
                && !(gpui::Modifiers {
                    shift: false,
                    ..modifiers
                })
                .modified()
            {
                gravity_uikit::overlay::traverse_focus(window, cx, modifiers.shift);
                cx.stop_propagation();
            }
        })
        .detach();

        gallery.open(cx);
        if !background {
            cx.activate(true);
        }
    });
}

#[cfg(test)]
#[gpui::test]
fn full_screen_resize_keeps_preview_visible_and_shortcut_reversible(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (gallery, cx) =
        cx.add_window_view(|window, cx| Gallery::new(Options::default(), window, cx));
    let scroll = cx.update(|_, cx| gallery.read(cx).content_scroll.clone());
    cx.simulate_resize(gpui::size(px(900.0), px(500.0)));
    cx.run_until_parked();
    assert!(scroll.bounds().size.width < px(900.0));
    for exit in ["alt-f", "escape"] {
        cx.simulate_keystrokes("alt-f");
        cx.run_until_parked();
        assert_eq!(scroll.bounds().size.width, px(900.0));
        cx.simulate_resize(gpui::size(px(540.0), px(500.0)));
        cx.run_until_parked();
        assert_eq!(
            scroll.bounds().size,
            gpui::size(px(540.0), px(500.0 - TITLEBAR_HEIGHT))
        );
        cx.simulate_keystrokes(exit);
        cx.update(|_, cx| assert!(!gallery.read(cx).preview_full_screen, "{exit}"));
        cx.run_until_parked();
        assert_eq!(
            scroll.bounds().size.height,
            px(500.0 - TITLEBAR_HEIGHT - COMPACT_TOOLBAR_HEIGHT)
        );
        cx.simulate_resize(gpui::size(px(900.0), px(500.0)));
        cx.run_until_parked();
        assert!(scroll.bounds().size.width < px(900.0));
    }
}

#[cfg(test)]
#[gpui::test]
#[ignore]
fn gallery_scroll_redraw(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(Options::default(), window, cx);
        gallery.selected = "colors";
        gallery.selected_example = Some("backgrounds");
        gallery
    });
    cx.simulate_resize(gpui::size(px(1280.), px(860.)));
    cx.run_until_parked();
    let scroll = cx.update(|_, cx| gallery.read(cx).content_scroll.clone());
    let mut samples = Vec::new();
    for i in 0..110 {
        let start = std::time::Instant::now();
        cx.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(1150.), px(450.)),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-32.))),
            touch_phase: if i == 0 {
                gpui::TouchPhase::Started
            } else {
                gpui::TouchPhase::Moved
            },
            ..Default::default()
        });
        cx.run_until_parked();
        if i >= 10 {
            samples.push(start.elapsed());
        }
        assert_eq!(scroll.offset().y, px(-32. * (i + 1) as f32));
    }
    samples.sort();
    eprintln!(
        "backgrounds scroll median {:?}, p95 {:?}",
        samples[50], samples[94]
    );
}

#[cfg(test)]
#[gpui::test]
#[ignore]
fn gallery_typing(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    for (section, field_context, key) in [
        ("text_input", "TextInput", "x"),
        ("text_area", "TextArea", "y"),
    ] {
        let (gallery, cx) = cx.add_window_view(|window, cx| {
            let mut gallery = Gallery::new(Options::default(), window, cx);
            gallery.selected = section;
            gallery.selected_example = Some("default");
            gallery.open_groups.insert("Inputs");
            gallery
        });
        for (width, x) in [(1280.0, 420.0), (540.0, 120.0)] {
            cx.simulate_resize(gpui::size(px(width), px(860.0)));
            cx.run_until_parked();
            let in_field = |window: &mut Window, cx: &mut App| {
                !gallery.read(cx).search.read(cx).is_focused(window)
                    && window
                        .context_stack()
                        .iter()
                        .any(|context| context.contains(field_context))
            };
            cx.simulate_click(gpui::point(px(x), px(74.0)), gpui::Modifiers::default());
            assert!(cx.update(in_field));
            cx.simulate_keystrokes("cmd-a");
            let mut samples = Vec::new();
            for i in 0..110 {
                let start = std::time::Instant::now();
                cx.simulate_keystrokes(key);
                cx.run_until_parked();
                if i >= 10 {
                    samples.push(start.elapsed());
                }
            }
            assert!(cx.update(in_field));
            cx.simulate_keystrokes("cmd-a cmd-c");
            let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
            assert_eq!(copied, Some(key.repeat(110)));
            samples.sort();
            eprintln!(
                "gallery typing {section} {width} median {:?}, p95 {:?}",
                samples[50], samples[94]
            );
        }
    }
}

#[cfg(test)]
#[gpui::test]
fn compact_search_opens_and_accepts_typing(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    cx.update(|cx| {
        gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
    });
    let (gallery, cx) =
        cx.add_window_view(|window, cx| Gallery::new(Options::default(), window, cx));
    cx.simulate_resize(gpui::size(px(540.0), px(600.0)));
    cx.run_until_parked();
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let gallery = gallery.read(cx);
        assert!(gallery.navigation_open);
        assert!(gallery.search.read(cx).is_focused(window));
    });
    #[cfg(debug_assertions)]
    assert_eq!(
        cx.debug_bounds("gallery-search-field").unwrap().size.height,
        px(36.0)
    );
    cx.simulate_keystrokes("l i n k");
    cx.update(|_, cx| assert_eq!(gallery.read(cx).search.read(cx).value(), "link"));
    cx.simulate_keystrokes("escape escape");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!gallery.read(cx).navigation_open));
}

#[cfg(test)]
#[gpui::test]
fn desktop_sidebar_updates_after_preview_edits(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(Options::default(), window, cx);
        gallery.selected = "text_input";
        gallery.selected_example = Some("default");
        gallery
    });
    cx.simulate_resize(gpui::size(px(1024.0), px(480.0)));
    cx.run_until_parked();
    let (tree, results) = cx.update(|_, cx| {
        let gallery = gallery.read(cx);
        (
            gallery.sidebar_scroll.clone(),
            gallery.search_scroll.clone(),
        )
    });
    let collapsed = tree.max_offset().y;
    cx.simulate_click(gpui::point(px(420.0), px(74.0)), gpui::Modifiers::default());
    cx.simulate_keystrokes("a b c");
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    });
    cx.simulate_keystrokes("b");
    cx.run_until_parked();
    assert!(results.max_offset().y > px(0.0));
    cx.simulate_keystrokes("u t t o n");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(gallery.read(cx).search.read(cx).value(), "button"));
    cx.simulate_keystrokes("home enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(gallery.read(cx).selected, "button"));
    assert!(tree.max_offset().y > collapsed);
    cx.update(|_, cx| {
        gallery.update(cx, |gallery, cx| {
            gallery.open_groups.remove("Inputs");
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert_eq!(tree.max_offset().y, collapsed);
}

#[cfg(test)]
#[gpui::test]
#[ignore]
fn gallery_search_redraw(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(Options::default(), window, cx);
        gallery.selected = "colors";
        gallery.selected_example = Some("backgrounds");
        gallery
    });
    cx.simulate_resize(gpui::size(px(1280.0), px(860.0)));
    cx.run_until_parked();
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    });
    let mut samples = Vec::new();
    let query = "textinput";
    let mut by_prefix = vec![Vec::new(); query.len()];
    for i in 0..11 {
        cx.simulate_keystrokes("cmd-a");
        for (index, key) in query.chars().enumerate() {
            let start = std::time::Instant::now();
            cx.simulate_keystrokes(&key.to_string());
            cx.run_until_parked();
            if i > 0 {
                let elapsed = start.elapsed();
                samples.push(elapsed);
                by_prefix[index].push(elapsed);
            } else if index == 0 {
                eprintln!("first search result layout {:?}", start.elapsed());
            }
        }
        cx.update(|_, cx| assert_eq!(gallery.read(cx).search.read(cx).value(), "textinput"));
    }
    for (i, times) in by_prefix.iter_mut().enumerate() {
        times.sort();
        eprintln!("search {} median {:?}", &query[..=i], times[5]);
    }
    samples.sort();
    eprintln!("search median {:?}, p95 {:?}", samples[45], samples[85]);
}

#[cfg(test)]
#[gpui::test]
fn search_preserves_preview_until_selection(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (gallery, cx) = cx.add_window_view(|window, cx| {
        let mut gallery = Gallery::new(Options::default(), window, cx);
        gallery.selected = "colors";
        gallery.selected_example = Some("backgrounds");
        gallery
    });
    cx.simulate_resize(gpui::size(px(1080.0), px(650.0)));
    cx.run_until_parked();
    let scroll = cx.update(|window, cx| {
        let scroll = gallery.read(cx).content_scroll.clone();
        scroll.set_offset(gpui::point(px(0.0), px(-300.0)));
        window.refresh();
        scroll
    });
    cx.run_until_parked();
    let bounds = scroll.bounds();
    let max = scroll.max_offset();
    assert!(max.y > px(300.0));
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    });
    for keys in ["b", "u t t o n", "home"] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        assert_eq!(scroll.bounds(), bounds);
        assert_eq!(scroll.max_offset(), max);
        assert_eq!(scroll.offset().y, px(-300.0));
    }
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(gallery.read(cx).selected, "button"));
    assert_eq!(scroll.offset().y, px(0.0));
    assert_ne!(scroll.max_offset(), max);
}

#[cfg(test)]
#[gpui::test]
fn compact_story_selection_focuses_preview_for_scrolling(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (gallery, cx) =
        cx.add_window_view(|window, cx| Gallery::new(Options::default(), window, cx));
    cx.simulate_resize(gpui::size(px(480.), px(420.)));
    cx.run_until_parked();
    let search = if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    };
    cx.simulate_keystrokes(search);
    cx.simulate_keystrokes("b a c k g r o u n d s home enter");
    cx.run_until_parked();
    cx.update(|window, cx| {
        let gallery = gallery.read(cx);
        assert!(!gallery.navigation_open);
        assert_eq!(gallery.selected, "colors");
        assert!(gallery.content_scroll.max_offset().y > px(0.));
        assert!(gallery.content_focus.is_focused(window));
    });
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    let offset = cx.read(|cx| gallery.read(cx).content_scroll.offset());
    assert!(offset.y < px(0.));
    cx.simulate_keystrokes(search);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|window, cx| {
        let gallery = gallery.read(cx);
        assert!(gallery.navigation_open);
        assert!(gallery.search.read(cx).is_focused(window));
        assert!(gallery.search.read(cx).value().is_empty());
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|window, cx| {
        let gallery = gallery.read(cx);
        assert!(!gallery.navigation_open);
        assert!(gallery.content_focus.is_focused(window));
        assert_eq!(gallery.content_scroll.offset(), offset);
    });
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn centered_modal_preview_respects_narrow_window(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let options = Options {
        bare: true,
        section: Some("modal".into()),
        example: Some("default".into()),
        ..Options::default()
    };
    let (_, cx) = cx.add_window_view(|window, cx| Gallery::new(options, window, cx));
    cx.simulate_resize(gpui::size(px(180.), px(430.)));
    cx.run_until_parked();
    let bounds = cx
        .debug_bounds("button-Show modal with dynamic content")
        .unwrap();
    assert!(
        bounds.left() >= px(0.) && bounds.right() <= px(180.),
        "{bounds:?}"
    );
}

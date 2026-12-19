use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    App, AppContext, Bounds, Context, Entity, KeyBinding, Menu, MenuItem, TaskExt, TitlebarOptions,
    Window, WindowBackgroundAppearance, WindowBounds, WindowOptions, actions, point, px, size,
};

use gravity_uikit::{ActiveTheme, copy_text};

use super::{Gallery, Options, component_docs::StorybookLink, theme_control};

actions!(
    gallery,
    [
        CloseWindow,
        CopyStorybookLink,
        OpenStorybookPreview,
        Quit,
        ViewRustExample
    ]
);

pub(super) struct GalleryWindow {
    options: Options,
    background: bool,
    opening: Cell<bool>,
    gallery: RefCell<Option<Entity<Gallery>>>,
}

impl GalleryWindow {
    pub(super) fn new(options: Options, background: bool) -> Rc<Self> {
        Rc::new(Self {
            options,
            background,
            opening: Cell::default(),
            gallery: RefCell::default(),
        })
    }

    pub(super) fn open(self: &Rc<Self>, cx: &mut App) {
        if !cx.windows().is_empty() || self.opening.replace(true) {
            return;
        }

        let existing = self.gallery.borrow().clone();
        let bounds = existing
            .as_ref()
            .and_then(|gallery| gallery.read(cx).saved_window_bounds)
            .unwrap_or_else(|| {
                WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(self.options.width), px(self.options.height)),
                    cx,
                ))
            });

        let owner = self.clone();
        let task = cx.open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                titlebar: Some(TitlebarOptions {
                    title: Some(self.options.title.clone().into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.), px(14.))),
                }),
                window_min_size: Some(size(px(520.), px(360.))),
                window_background: WindowBackgroundAppearance::Opaque,
                focus: !self.background,
                show: self.options.render.is_none(),
                ..Default::default()
            },
            move |window, cx| {
                if !owner.background {
                    window.activate_window();
                }
                let gallery = if let Some(gallery) = existing {
                    gallery.update(cx, |gallery, cx| {
                        gallery.appearance =
                            theme_control::apply(gallery.options.theme, window, cx);
                        gallery._keyboard = Gallery::bind_window(window, cx);
                    });
                    gallery
                } else {
                    cx.new(|cx| Gallery::new(owner.options.clone(), window, cx))
                };
                owner.gallery.replace(Some(gallery.clone()));
                gallery
            },
        );
        #[cfg(feature = "native-capture")]
        if let Some(path) = self.options.render.clone() {
            cx.spawn(async move |cx| {
                let result = async {
                    let handle = task.await?;
                    render_gallery(handle, path, cx).await
                }
                .await;
                if let Err(error) = result {
                    eprintln!("Gallery render failed: {error:#}");
                    std::process::exit(1);
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
            return;
        }
        let owner = self.clone();
        cx.spawn(async move |_| {
            let result = task.await;
            owner.opening.set(false);
            result
        })
        .detach_and_log_err(cx);
    }
}

#[cfg(feature = "native-capture")]
async fn render_gallery(
    handle: gpui::WindowHandle<Gallery>,
    path: std::path::PathBuf,
    cx: &mut gpui::AsyncApp,
) -> gpui::Result<()> {
    let window = handle.into();
    cx.update_window(window, |_, window, cx| window.draw(cx).clear(cx))?;
    cx.background_executor()
        .timer(std::time::Duration::from_millis(800))
        .await;
    let frame = cx.update_window(window, |_, window, cx| {
        window.draw(cx).clear(cx);
        window.render_to_image()
    })??;
    frame.save(path)?;
    Ok(())
}

pub(super) fn install_commands(cx: &mut App) {
    cx.on_action(|_: &ViewRustExample, cx| {
        with_gallery_window(cx, |gallery, _, cx| gallery.open_rust_example(cx));
    });
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &CloseWindow, cx| {
        with_gallery_window(cx, |gallery, window, _| {
            gallery.remember_window_bounds(window);
            window.remove_window();
        });
    });
    cx.on_action(|_: &CopyStorybookLink, cx| {
        with_gallery_window(cx, |gallery, _, cx| {
            if let Some(url) = gallery.storybook_link(cx.theme().mode, StorybookLink::Manager) {
                copy_text(cx, url);
            }
        });
    });
    cx.on_action(|_: &OpenStorybookPreview, cx| {
        with_gallery_window(cx, |gallery, _, cx| {
            let mode = cx.theme().mode;
            if let Some(url) = gallery
                .storybook_link(mode, StorybookLink::Isolation)
                .or_else(|| gallery.storybook_link(mode, StorybookLink::Manager))
            {
                cx.open_url(&url);
            }
        });
    });
    let (quit, close) = if cfg!(target_os = "macos") {
        ("cmd-q", "cmd-w")
    } else {
        ("ctrl-q", "ctrl-w")
    };
    cx.bind_keys([
        KeyBinding::new(quit, Quit, None),
        KeyBinding::new(close, CloseWindow, None),
    ]);
    cx.set_menus(vec![
        Menu {
            disabled: false,
            name: "Gravity UI Gallery".into(),
            items: vec![MenuItem::action("Quit Gravity UI Gallery", Quit)],
        },
        Menu {
            disabled: false,
            name: "File".into(),
            items: vec![
                MenuItem::action("View Rust Example", ViewRustExample),
                MenuItem::action("Copy Storybook Link", CopyStorybookLink),
                MenuItem::action("Open Storybook Preview", OpenStorybookPreview),
                MenuItem::separator(),
                MenuItem::action("Close Window", CloseWindow),
            ],
        },
    ]);
}

fn with_gallery_window(
    cx: &mut App,
    handler: impl FnOnce(&mut Gallery, &mut Window, &mut Context<Gallery>) + 'static,
) {
    cx.defer(move |cx| {
        if let Some(handle) = cx
            .windows()
            .into_iter()
            .find_map(|window| window.downcast::<Gallery>())
        {
            let _ = handle.update(cx, handler);
        }
    });
}

#[cfg(target_os = "macos")]
#[allow(deprecated, unexpected_cfgs)]
pub(super) fn reopen_on_activation(cx: &App, gallery: Rc<GalleryWindow>) {
    use block::ConcreteBlock;
    use cocoa::{
        appkit::NSApplication,
        base::{id, nil},
        foundation::NSString,
    };
    use objc::{class, msg_send, sel, sel_impl};

    let executor = cx.foreground_executor().clone();
    let app = cx.to_async();
    let handler = ConcreteBlock::new(move |_: id| {
        let gallery = gallery.clone();
        let app = app.clone();
        executor
            .spawn(async move {
                let _ = app.update(|cx| gallery.open(cx));
            })
            .detach();
    })
    .copy();

    unsafe {
        let center: id = msg_send![class!(NSNotificationCenter), defaultCenter];
        let queue: id = msg_send![class!(NSOperationQueue), mainQueue];
        let application = NSApplication::sharedApplication(nil);
        let name = NSString::alloc(nil).init_str("NSApplicationDidBecomeActiveNotification");
        let _: id = msg_send![center, addObserverForName: name object: application queue: queue usingBlock: &*handler];
        let _: () = msg_send![name, release];
    }
}

#[cfg(not(target_os = "macos"))]
pub(super) fn reopen_on_activation(_: &App, _: Rc<GalleryWindow>) {}

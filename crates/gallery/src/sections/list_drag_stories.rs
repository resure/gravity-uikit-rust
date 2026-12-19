use gpui::{
    App, BoxShadow, Context, Entity, FocusHandle, IntoElement, Render, SharedString, Window, div,
    point, prelude::*, px,
};

use gravity_uikit::theme::direction;
use gravity_uikit::{
    Avatar, AvatarSize, Button, List, ListItemView, ListReorderEvent, ListVirtualization, Sheet,
    Text, TextColor, h_flex, v_flex,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "drag-and-drop",
        title: "Drag And Drop",
    },
    ExampleInfo {
        id: "drag-and-drop-virtualized",
        title: "Drag And Drop Virtualized",
    },
    ExampleInfo {
        id: "drag-and-drop-custom-row",
        title: "Drag And Drop Custom Row",
    },
    ExampleInfo {
        id: "drag-and-drop-in-sheet",
        title: "Drag And Drop In Sheet",
    },
    ExampleInfo {
        id: "drag-and-drop-in-sheet-virtualized",
        title: "Drag And Drop In Sheet Virtualized",
    },
    ExampleInfo {
        id: "pragmatic-drag-and-drop",
        title: "Pragmatic Drag And Drop",
    },
    ExampleInfo {
        id: "pragmatic-drag-and-drop-virtualized",
        title: "Pragmatic Drag And Drop Virtualized",
    },
    ExampleInfo {
        id: "dnd-kit",
        title: "Dnd Kit",
    },
    ExampleInfo {
        id: "dnd-kit-virtualized",
        title: "Dnd Kit Virtualized",
    },
];

const VINYL: &[&str] = &[
    "Body & Soul",
    "Let's Hear it For the Boy",
    "Rag Doll",
    "Crying",
    "This Guy's in Love With You",
    "(Let Me Be Your) Teddy Bear",
    "Purple Rain",
    "Hot Child In The City",
];

const VINYL_ARCHIVE: &[&str] = &[
    "I'm a Believer (Original Score remaster — Managed high-level matrices)",
    "Hot Stuff",
    "Hey Ya!",
    "Cry Like a Baby",
    "Lady Marmalade (Voulez-Vous Coucher Aver Moi Ce Soir?) (Eclectic remaster — Sharable mission-critical complexity)",
    "Can't Help Falling in Love",
    "Maybellene",
    "Walk On By",
    "A Whiter Shade of Pale (J-Pop remaster — Visionary regional complexity)",
    "After You've Gone",
    "Gonna Make You Sweat (Everybody Dance Now)",
    "Rolling In The Deep",
    "Night Fever (Chanukah remaster — Open-source zero tolerance pricing structure)",
    "Stardust",
    "Tik-Toc",
    "Glamorous",
    "Love In This Club (Tex-Mex remaster — Synchronised asymmetric encoding)",
    "(I've Had) the Time of My Life",
    "Tossing & Turning",
    "A-Tisket A-Tasket",
    "Bye Bye, Blackbird (Chicago House remaster — Business-focused 24/7 initiative)",
    "One Sweet Day",
    "Rag Mop",
    "Shadow Dancing",
];

const PLAYLIST: &[&str] = &[
    "Rosanna",
    "You Make Me Feel Brand New",
    "Waiting For a Girl Like You",
    "Nights in White Satin",
    "All I Have to Do is Dream",
    "Ain't No Mountain High Enough",
];

const SHEET_ARCHIVE: &[&str] = &[
    "(Sexual) Healing",
    "California Dreamin'",
    "I Wanna Dance With Somebody (Who Loves Me)",
    "Some Enchanted Evening",
    "You Always Hurt the One You Love",
    "I Went to Your Wedding",
    "Downtown",
    "Heart of Gold",
    "Kiss & Say Goodbye",
    "Born to Run",
    "Revolution",
    "Wabash Cannonball",
    "Loving You",
    "Soul Man",
    "Heartbreak Hotel",
    "Me & Mrs Jones",
    "Judy in Disguise (With Glasses)",
];

const PRAGMATIC: &[&str] = &[
    "Sunshine of Your Love",
    "Strawberry Fields Forever",
    "Tha Crossroads",
    "Colors of the Wind",
    "April Showers",
    "Somebody That I Used to Know",
    "Me & Mrs Jones",
    "Living For the City",
];

const PRAGMATIC_ARCHIVE: &[&str] = &[
    "Baby One More Time",
    "Someday",
    "Riders On the Storm",
    "That Old Black Magic",
    "My Guy",
    "Baby One More Time",
    "Angie",
    "Shining Star",
    "Make Love to Me",
    "Tonight's the Night (Gonna Be Alright)",
    "Empire State Of Mind",
    "Burn",
    "Another Night",
    "Save the Best For Last",
    "The Glow-Worm",
    "Soldier Boy",
    "Chapel of Love",
    "Burn",
    "Cherry Pink & Apple Blossom White",
    "Take My Breath Away",
    "Brown Eyed Girl",
    "Tears in Heaven",
    "Peggy Sue",
    "You Are the Sunshine of My Life",
];

const DND_KIT: &[&str] = &[
    "Drop it Like It's Hot",
    "I Get Around",
    "Time After Time",
    "Low",
    "Tears in Heaven",
    "Sailing",
    "Stormy Weather (Keeps Rainin' All the Time)",
    "Need You Now",
];

const DND_KIT_ARCHIVE: &[&str] = &[
    "Just My Imagination (Running Away With Me)",
    "Penny Lane",
    "Beauty & the Beast",
    "Ring of Fire",
    "Do Wah Diddy Diddy",
    "Cheek to Cheek",
    "Freak Me",
    "Nothing Compares 2 U",
    "Candy Man",
    "We Are the Champions",
    "Change the World",
    "Ode To Billie Joe",
    "Low",
    "Angie",
    "This Land is Your Land",
    "Bridge Over Troubled Water",
    "Two Hearts",
    "Give Me Everything",
    "Will You Love Me Tomorrow",
    "Love Letters in the Sand",
    "Will You Love Me Tomorrow",
    "Blue Tango",
    "All Out of Love",
    "Keep On Loving You",
];

const SPEAKERS: &[(&str, &str)] = &[
    ("Sadye Schaefer", "SadyeSchaefer.Mueller66@mail.example"),
    ("Leslie Von", "LeslieVon.Sporer87@example.com"),
    ("Vladimir Beatty", "VladimirBeatty54@mail.example"),
    ("Mike Bradtke", "MikeBradtke.Leffler@example.com"),
    ("Margarete Kunde", "MargareteKunde_Kovacek96@example.com"),
    ("Lavonne Kulas", "LavonneKulas42@mail.example"),
];

struct DragRow {
    id: SharedString,
    title: SharedString,
    detail: Option<&'static str>,
}

enum Preview {
    List { width: f32 },
    Sheet { title: &'static str },
}

struct SortableList {
    id: &'static str,
    label: &'static str,
    viewport_height: Option<f32>,
    rows: Vec<DragRow>,
    #[cfg(test)]
    renders: usize,
}

struct ListDragStory {
    preview: Preview,
    list: Entity<SortableList>,
    open: bool,
    opener: FocusHandle,
}

impl ListDragStory {
    fn new(id: &'static str, cx: &mut Context<Self>) -> Self {
        let (label, preview, viewport_height, rows) = match id {
            "drag-and-drop" => (
                "Vinyl",
                Preview::List { width: 320.0 },
                None,
                tracks(VINYL, VINYL.len(), false),
            ),
            "drag-and-drop-virtualized" => (
                "Vinyl archive",
                Preview::List { width: 400.0 },
                Some(480.0),
                tracks(VINYL_ARCHIVE, 1000, true),
            ),
            "drag-and-drop-custom-row" => {
                ("Speakers", Preview::List { width: 360.0 }, None, speakers())
            }
            "drag-and-drop-in-sheet" => (
                "Playlist",
                Preview::Sheet { title: "Playlist" },
                None,
                tracks(PLAYLIST, PLAYLIST.len(), false),
            ),
            "drag-and-drop-in-sheet-virtualized" => (
                "Archive",
                Preview::Sheet { title: "Archive" },
                Some(320.0),
                tracks(SHEET_ARCHIVE, 500, false),
            ),
            "pragmatic-drag-and-drop" => (
                "Playlist",
                Preview::List { width: 320.0 },
                None,
                tracks(PRAGMATIC, PRAGMATIC.len(), false),
            ),
            "pragmatic-drag-and-drop-virtualized" => (
                "Big queue",
                Preview::List { width: 400.0 },
                Some(480.0),
                tracks(PRAGMATIC_ARCHIVE, 2000, true),
            ),
            "dnd-kit" => (
                "Queue",
                Preview::List { width: 320.0 },
                None,
                tracks(DND_KIT, DND_KIT.len(), false),
            ),
            "dnd-kit-virtualized" => (
                "Big sortable queue",
                Preview::List { width: 400.0 },
                Some(480.0),
                tracks(DND_KIT_ARCHIVE, 2000, true),
            ),
            _ => unreachable!(),
        };
        Self {
            preview,
            list: cx.new(|_| SortableList {
                id,
                label,
                viewport_height,
                rows,
                #[cfg(test)]
                renders: 0,
            }),
            open: false,
            opener: cx.focus_handle(),
        }
    }

    fn sheet(&self, title: &'static str, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .child(
                Button::new("list-story-open-sheet")
                    .label("Open the sheet")
                    .with_focus_handle(self.opener.clone())
                    .on_click(cx.listener(|story, _, _, cx| {
                        story.open = true;
                        cx.notify();
                    })),
            )
            .child(
                Sheet::new("list-story-sheet")
                    .open(self.open)
                    .title(title)
                    .return_focus(self.opener.clone())
                    .on_close({
                        let story = cx.weak_entity();
                        move |_, cx| {
                            let _ = story.update(cx, |story, cx| {
                                story.open = false;
                                cx.notify();
                            });
                        }
                    })
                    .child(self.list.clone()),
            )
    }
}

impl SortableList {
    fn sortable(&self, cx: &mut Context<Self>) -> List {
        let rtl = direction(cx).is_rtl();
        let reorder = cx.listener(|story, event: &ListReorderEvent, _, cx| {
            if event.apply(&mut story.rows, |row| row.id.as_ref()) {
                cx.notify();
            }
        });
        List::new(self.id)
            .accessibility_label(self.label)
            .keyboard_navigation(true)
            .items(self.rows.iter().map(|row| {
                let title = row.title.clone();
                let item = ListItemView::new(row.id.clone())
                    .title(title.clone())
                    .slot_metrics(px(12.0), px(8.0))
                    .wrap_title(true);
                match row.detail {
                    Some(detail) => Self::speaker_row(item, title, detail, rtl),
                    None => item,
                }
            }))
            .on_reorder(move |event, window, cx| reorder(&event, window, cx))
    }

    fn speaker_row(
        item: ListItemView,
        title: SharedString,
        detail: &'static str,
        rtl: bool,
    ) -> ListItemView {
        item.render_row(move |row, state, theme| {
            let outline = if state.active {
                theme.color.line_brand
            } else {
                theme.color.line_generic
            };
            row.h(px(60.0))
                .px(px(12.0))
                .gap(px(12.0))
                .mb(px(8.0))
                .rounded(px(12.0))
                .bg(theme.color.base_float)
                .shadow(vec![BoxShadow {
                    inset: false,
                    color: outline.into(),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(2.0),
                }])
                .child(
                    h_flex()
                        .when(rtl, |person| person.flex_row_reverse())
                        .items_center()
                        .gap(px(8.0))
                        .child(Avatar::text(title.clone()).size(AvatarSize::S))
                        .child(
                            v_flex()
                                .when(rtl, |details| details.items_end())
                                .child(Text::new(title))
                                .child(Text::new(detail).color(TextColor::Secondary)),
                        ),
                )
        })
    }

    fn virtualized(&self, height: f32, cx: &mut Context<Self>) -> List {
        self.sortable(cx)
            .max_height(px(height))
            .virtualization(ListVirtualization::default())
    }
}

impl Render for SortableList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(test)]
        {
            self.renders += 1;
        }
        match self.viewport_height {
            Some(height) => self.virtualized(height, cx),
            None => self.sortable(cx),
        }
    }
}

impl Render for ListDragStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.preview {
            Preview::List { width } => div().w(px(width)).max_w_full().child(self.list.clone()),
            Preview::Sheet { title } => self.sheet(title, cx),
        }
    }
}

fn tracks(titles: &[&str], count: usize, padded: bool) -> Vec<DragRow> {
    titles
        .iter()
        .cycle()
        .take(count)
        .enumerate()
        .map(|(index, title)| {
            let index = index + 1;
            DragRow {
                id: format!("track-{index}").into(),
                title: if padded {
                    format!("{index:04} · {title}")
                } else {
                    format!("{index} · {title}")
                }
                .into(),
                detail: None,
            }
        })
        .collect()
}

fn speakers() -> Vec<DragRow> {
    SPEAKERS
        .iter()
        .enumerate()
        .map(|(index, &(name, address))| DragRow {
            id: format!("person-{}", index + 1).into(),
            title: name.into(),
            detail: Some(address),
        })
        .collect()
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(id, cx, |_, cx| ListDragStory::new(id, cx))
}

#[gpui::test]
fn hidden_archive_skips_list_rendering(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(|cx| {
        gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
    });
    let (view, cx) =
        cx.add_window_view(|_, cx| ListDragStory::new("drag-and-drop-in-sheet-virtualized", cx));
    cx.run_until_parked();
    let list = cx.update(|_, cx| view.read(cx).list.clone());
    assert_eq!(cx.update(|_, cx| list.read(cx).renders), 0);
    cx.update(|_, cx| {
        view.update(cx, |story, cx| {
            story.open = true;
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert!(cx.update(|_, cx| list.read(cx).renders) > 0);
}

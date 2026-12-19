# Porting parity

Status of the Gravity UI → GPUI port. The port tracks `@gravity-ui/uikit` **v8.3.0**
(the checkout in `../uikit`).

Legend: ✅ ported & visually verified (light + dark) · ◐ ported with documented web-only
deviations · ⬜ not ported.

Every component below is implemented in `crates/uikit/src/components/`, has a gallery section in
`crates/gallery/src/sections/`, reference screenshots under `reference/<component>/` and, for the
QA-verified families, side-by-side montages in `reference/compare/`. Module-level docs in the
source carry the exact Gravity files, CSS class blocks and deviations. Use
`scripts/reference_shots.cjs --bundled-inter` when Google Fonts is unavailable so screenshots
use the same Inter faces as the native gallery.

The native gallery has routes for all 471 stories in the pinned Storybook index. It uses the Storybook
component groups, relevance-ranked search across story names and paths with typo tolerance,
keyboard navigation for search results and the story tree, Storybook-style theme, direction, and platform menus,
and a compact navigation drawer. Accordion, Action Tooltip, Actions Panel, Alert, Arrow Toggle,
Avatar, Avatar Stack, Breadcrumbs, Button, Card, Checkbox, Clipboard Button, Clipboard Icon,
Color Picker, Definition List, Dialog, Disclosure, Divider, Drawer, DropdownMenu, File Drop Zone, File Preview,
Help Mark, Hotkey, Icon, Label, Link, List, ListItemView, Loader, Menu, Modal, Number Input, Overlay,
Palette, Pagination, Password Input, Pin Input, Placeholder Container, Popover, Popup, Portal,
Progress, Radio, Radio Group, Segmented Radio Group, Select, Sheet, Skeleton, Slider, Spin, Stepper,
Suggest, Switch, TabList, Text, Text Area, Text Input, ThemeProvider, Toaster, Toc, Tooltip, User,
and User Label have individual Storybook examples. Foundations includes all six Colors stories,
with panel background switching and copyable tokens, plus the Fonts and Variants stories with
copyable CSS and SCSS typography recipes. The Layout group exposes the pinned Col,
Container, Flex, and Row stories. Legacy Menu and DropdownMenu use their own row spacing and
colors with the same native keyboard and submenu runtime. The Legacy group also includes
the original List and List / Item stories, Table stories for selection, actions, copy and sorting,
and TableColumnSetup.
Branding includes a live preview of generated brand tokens and a Palette Generator with
editable contrast bases and copyable CSS or SCSS. Use `GRAVITY_GALLERY_BRAND_SEED=ffbe5c`
to start either Branding story with the color in its reference capture. The Hooks group includes
all six pinned stories, covering async actions, responsive collapse, seeded avatar colors, file
drops, and the native file chooser.
Explorer stories use the Storybook canvas in normal and full-screen previews. Padded stories
start 16 px from the canvas edge, and centered stories use the full canvas. Component landing
pages use 66 pinned Storybook documents with native typography, property tables, and 50 embedded
native stories. Embedded previews follow the upstream canvas padding and centering. Tables size
their columns to content and preserve cell alignment. A table that exceeds the available width
has a draggable overlay thumb and can be panned with Left and Right when focused. The
documents retain upstream prose and property references. The code examples come from the
native gallery sources. Long source lines use the shared horizontal viewport.
Documentation links jump to headings and open matching native docs or examples. Tab reaches
individual links, Enter follows them, and dragging selects text across links. Keyboard focus
reveals a link even when it is clipped by a property table or lies below the page viewport.
Page Up, Page Down, Home, and End scroll the focused preview pane in docs and stories.
Tab reaches the pane when its content overflows. Clicking blank preview space moves focus off
the current control. Unmapped Storybook routes and links to source files open in the browser.
Every embedded example offers Show Rust and Copy Rust for the source of its native preview.
Full Rust source opens the gallery file at the example’s declaration. Switching between the
example and the file preserves each view’s scroll position. Source panels are selectable and use
Gravity color tokens to highlight Rust syntax. Tab reaches source panels and their buttons.
Left and Right scroll long lines inside the focused panel, and a draggable rail appears when
the lines overflow. The Rust example dialog scrolls both axes in one viewport so the horizontal
rail stays above the footer even at the start of a long file.
The List drag-and-drop integration examples use the native reorder runtime. Their names and
preview settings follow the web fixtures, including the virtualized and sheet variants.
Pagination's custom and anchor examples update the native preview. The anchor example resets focus
on navigation, and the custom example keeps it. Link's Showcase shares visited state across links
to its sample destination within the preview.
Expand a component row, search by story title or a path such as Button / Loading, or launch
`cargo run -p gravity-uikit-gallery -- --path /story/components-inputs-button--loading` to open
an example in the explorer. Storybook share URLs carry the selected story or docs
heading and can initialize the preview theme, direction, and platform.
File → Copy Storybook Link and docs heading links capture the current preview settings.
The story toolbar opens the upstream iframe in isolation with those settings. The System
theme shares the window's resolved light or dark appearance.
Alt+Left and Alt+Right move between stories and component landing pages in explorer order.
Alt+Up and Alt+Down jump to an adjacent component. The shortcuts stop at the ends of the explorer.
On macOS, Cmd+W closes the gallery window and the Dock or app switcher reopens it at its previous
size and position. Cmd+Q quits the gallery, including when its window is closed.
Desktop and Mobile change component behavior at the current window size.
Focusing an empty search shows recent sections for the current window. Clear keeps the newest entry,
and the search results scroll independently of the explorer.
The desktop sidebar can be resized by dragging its divider or using the arrow keys. Alt+S hides it
or restores its last width. When the focused sidebar closes, focus moves to Show sidebar. Reopening
with Alt+S focuses the sidebar. The sidebar, search results, and preview use the shared
scroll container. Its narrow scrollbar thumbs appear during scrolling and fade after it stops.
A nested viewport uses wheel movement until it reaches an edge, where further movement can
scroll its parent. Focused ScrollContainers also pass scroll keys to the nearest enclosing
ScrollContainer that can move. Up and Down move 40 pixels. Space and Shift+Space page forward
and backward. Tabbing into a hidden nested panel reveals it without resetting its scroll position.
Divider Vertical and Custom, Hotkey Examples, Palette Columns, and wide Table stories have local
horizontal rails when their content exceeds the pane width. Palette Columns wraps at the pane
width and retains its fixed palette widths within the scrollable area. Arrow navigation scrolls
the focused cell into view on either axis.
The toolbar's full-screen preview preserves its state as the window narrows and widens.
Alt+F toggles the desktop full-screen preview, and Escape or Show sidebar restores
navigation. Reload story and Alt+R reset the current example and preserve the preview settings and
scroll position. The palette button imports colors,
installed font families, typography sizes, line heights,
group weights, border radii, scrollbar width, Button styling including border and keyboard focus
outline width, color and pattern, TextInput and TextArea styling, Popup styling, Toaster width, padding, and item gap, and responsive
Modal dimensions from Gravity CSS or JSON into the story preview. Modal width and height
constraints accept pixels, percentages, viewport width and height units, and calculations that
combine them. Toaster widths accept the same length expressions.
The monospace editor accepts a pasted export
or opens a file through the native picker. Applied imports are saved in the platform configuration
directory under `gravity-uikit-gallery` and restored on launch. Reset theme clears the saved import.
Use `GRAVITY_GALLERY_CONFIG_DIR` to use a separate settings directory. Use `--bare` for captures
with built-in tokens and without the navigation or scrollbar.

## Foundations

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| Design tokens (`--g-*`) | `theme/tokens.rs` | ✅ | Generated from Gravity's compiled theme CSS: 449 colour tokens across four themes, 21 text variants, radii, fonts |
| `ThemeProvider` and built-in themes | `theme/mod.rs` | ✅ | `Theme` global, nested theme, direction, and mobile scopes with matching deferred overlays, light, dark, light-hc and dark-hc modes, and customizable OS appearance mappings |
| `Text` | `typography.rs` | ✅ | All 21 variants, theme text colours, independent inheritance of typography and colour, accent weights, visual-end ellipsis including preserved multi-line whitespace and single-line clamping, line clamp, decorations, and explicit break-all, break-word and break-spaces modes with matching emergency breaks near nonbreaking spaces |
| `Icon` | `icons.rs` | ✅ | Complete `@gravity-ui/icons` set (809 icons); painted directly so `currentColor` inheritance works |
| `Layout` (`Box`, `Grid`, `Row`, `Col`, `Flex`, `Container`) | `layout.rs` | ◐ | Gravity viewport breakpoints and nested spacing scopes, responsive Box and Flex spacing, RTL Flex and Grid placement, fixed, fractional, percentage, intrinsic, and minmax tracks with named areas, responsive automatic spans, sparse and dense row or column flow, implicit track sizes, and inline and block item alignment. Row/Col supports 12 columns, and Container passes down gutters and adjacent-row gaps. |
| `text()` utility | `typography::TextStyled` | ✅ | Apply any text variant to any GPUI element |

## Inputs

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Button` | `button.rs` | ✅ | 22 views, 5 sizes, 14 pins, selected and disabled states, animated loading stripes that follow the corner shape and freeze with reduced motion, RTL start/end icons and pins, visual-end label truncation, keyboard focus outline, 150 ms color transition, 96% pointer/Space press and 100 ms eased release, native URL activation on click or Enter, typed style overrides with asymmetric corners and dotted borders |
| `Checkbox` | `checkbox.rs` | ✅ | `s`/`m`/`l`, checked and indeterminate states, first-line label alignment, RTL label and indicator layout, and Space activation |
| `Radio` | `radio.rs` | ✅ | Controlled or opt-in initial state, sizes, first-line label alignment, RTL label and indicator layout, focus, 100 ms fill and fade, and 200 ms indicator motion |
| `RadioGroup` | `radio_group.rs` | ✅ | Horizontal options wrap at narrow widths, vertical layout, controlled or default selection, one Tab stop, directional arrows wrap and skip disabled options, and Space activation |
| `SegmentedRadioGroup` | `segmented_radio_group.rs` | ✅ | Button-group skin with 150 ms color transitions, controlled or default selection, mirrored RTL segments and icons, rich option content, anchored keyboard and hover tooltips, and directional roving focus. Disabled options can show a tooltip on hover. |
| `Switch` | `switch.rs` | ✅ | Sizes, checked, disabled and loading states, first-line label alignment, RTL label and thumb motion, keyboard focus outline, 100 ms track color and 150 ms thumb transitions, and reduced-motion loading ring |
| `TextInput` | `text_input.rs` | ◐ | Native selection, clipboard, IME, grouped undo and redo with selection restoration, Gravity size and pin geometry, accessory focus, per-control colors and asymmetric corners, clear and error states, scoped paragraph direction, and mixed-run caret affinity and selection. Some glyph hit positions still differ from the browser. |
| `TextArea` | `text_input.rs` | ◐ | Multiline editing with grouped undo and redo, fixed rows, explicit height or auto-grow, per-control colors and borders, wheel scrolling and 150 ms keyboard paging that preserves the caret and carries momentum through repeated or reversed page keys, rich inline-end notes, overflow-aware Clear, scoped paragraph direction, and caret placement that preserves the visual row at a soft-wrap boundary. Some glyph hit positions and wrapping details still differ from the browser. |
| `PasswordInput` | `text_input.rs` | ✅ | Masked editing with undo and redo, custom end content before copy and reveal, and anchored action tooltips |
| `NumberInput` | `number_input.rs` | ✅ | Controlled or default values, bounds, decimal and integer stepping, Shift steps, Home/End, blur formatting, native text editing, and mirrored step controls and validation placement in RTL |
| `PinInput` | `pin_input.rs` | ✅ | Controlled or default cells, masked and token modes, mirrored RTL cells and horizontal arrows, one roving Tab stop, gap-preserving edits, native composition, whole-code paste, and completion feedback |
| `Slider` | `slider.rs` | ✅ | Controlled or owned single and range values, implicit starts from the minimum, start point or inverted maximum, separate thumb focus and keyboard steps, RTL direction, clickable marks, anchored tooltips, optional mark snapping, and keyboard focus transfer when crossing thumbs meet |
| `Select` | `select.rs` | ✅ | Controlled or owned selection, mobile sheet and desktop popup, custom triggers, selection and counter rendering, custom filter rules and popup contents, inline or external validation, keyboard typeahead, loader-driven paging, RTL layout, focus return, and grouped or variable-height virtualization. Closing retains the option list and filter until the transition finishes. |
| `Suggest` (Lab) | `suggest.rs` | ◐ | Editable autocomplete with caller-provided options, input-owned focus, pointer and keyboard activation, controlled or owned open and active states, natural, fit and fixed widths, ordered and automatic placement, field anchoring above validation text, wrapping option labels, custom editor and results, and loader-driven virtualization. Pointer presses in the results panel preserve the editor's focus. Custom results can keep headers and footers fixed within the 40% viewport cap. Tab follows custom panel controls in both deferred and inline popups. |
| `ClipboardButton` | `clipboard_button.rs` | ✅ | Clipboard icons, configurable ActionTooltip labels, controlled status or opt-in 1200 ms feedback |
| `FileDropZone` | `file_drop_zone.rs` | ✅ | Native chooser and drag/drop, shared accept and count validation, mixed-drop rejection reasons, keyboard activation, and custom content |
| `FilePreview` | `file_preview.rs` | ◐ | 10 file types, rounded center-cropped previews in both layouts, local and inline images, HTTP(S) thumbnails through the host HTTP client, and error fallback. Selected cards have an outside outline, and Enter and Space activate the card on keydown. Desktop actions can open a URL. RTL mirrors desktop and mobile action controls while retaining logical Tab order. The scoped mobile action sheet restores focus to its trigger. |

## Data display

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Card` | `card.rs` | ✅ | Views, themes, custom styles, action and selection modes, inset selection border, Enter and Space activation on keydown, and keyboard focus styling |
| `Label` (tag/badge) | `label.rs` | ✅ | Sizes `2xs`–`m`, 8 themes, mirrored RTL icon, key, value and close geometry, separate action hit targets and keyboard focus, 150 ms eased hover, 100 ms copy and close press motion, a clipped loading gradient, ellipsis, and one-second copy feedback |
| `Avatar` | `avatar.rs` | ✅ | Sizes, themes, initials, rounded center-cropped images, GIF playback, and fallback images |
| `AvatarStack` | `avatar_stack.rs` | ✅ | Overlapping avatars, mirrored RTL stack and counter, keyboard-accessible More badge, and intrinsically sized custom badge content |
| `User` | `user.rs` | ✅ | Mirrored avatar and text layout, plain-text ellipsis, and optional native views for the avatar, name, and description. Compact sizes hide both plain and custom descriptions. |
| `UserLabel` | `user_label.rs` | ✅ | Compact identity pill with mirrored RTL avatar and close control, separate keyboard focus, and full-height hit areas |
| `DefinitionList` | `definition_list.rs` | ✅ | Responsive terms and descriptions, RTL term, leader, note, and copy layout, emergency wrapping for long values, help popovers, and shared keyboard and hover copy feedback |
| `List` / `ListItemView` | `list.rs` | ✅ | Rich rows, controlled or default single and multiple selection, range selection and select-all, keyboard navigation and typeahead, sections, and variable-height virtualization with measurement correction and an anchored scroll position. Keyboard navigation reveals the nearest edge of an oversized row. Opt-in pointer and keyboard reordering with virtualized autoscroll. Row slots, scrollbars, and horizontal cell navigation follow the scoped direction. Opt-in controlled transfers between flat Lists in the same window |
| `ListVirtualizer` | `list_virtualizer.rs` | ◐ | Scoped List and Select thresholds, nested overrides, overscan and estimates across deferred overlays. List can measure custom rows. Select uses resolved option heights. |
| `Virtualizer` | `virtualizer.rs` | ◐ | Standalone custom row trees, top-level measurement and group-based estimate correction, top-level overscan, and persisted rows. Loading triggers near the end or when a loader is attached to a viewport with no overflow. Virtualized nested rows use their supplied heights and keep their ancestor rows mounted. With virtualization disabled, rows flow at their rendered heights and scroll commands use the laid-out geometry. The viewport has a keyboard focus outline and uses the shared fading scrollbar, mirrored in RTL. It preserves its visible anchor when groups expand or collapse, and index jumps track late measurements until they settle or user input takes over. |
| `Toc` | `toc.rs` | ✅ | Nested items, RTL indentation and active marker, depth-first Tab navigation, scrolling entire wrapped entries into view, and app-routed destinations with link keyboard behavior |
| `Table` | `table.rs` | ◐ | Native table with legacy Gravity cell metrics, mirrored RTL columns and alignment, striping, selection, and hover. Start and end columns can stay pinned while the shared horizontal container scrolls. Header and body text truncate with an ellipsis by default and support opt-in word wrapping. Modern data-table behaviors live in `@gravity-ui/table`. |
| `TableColumnSetup` | `table_column_setup.rs` | ◐ | Anchored desktop and bottom-sheet mobile column picker with staged or immediate updates, selection and reset controls, optional filtering, sticky boundaries, native pointer and keyboard reordering, and custom labels and controls. On open, the list receives focus so arrow keys can move to the first or last row. Default filtering keeps custom-rendered titles visible. |
| `PlaceholderContainer` | `placeholder_container.rs` | ✅ | Row and column layouts, inline-start and center alignment, mirrored images and actions in RTL, rich title and description, and GPUI image sources |

## Feedback

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Alert` | `alert.rs` | ✅ | Themes, filled and outlined views, baseline and centered alignment, RTL icon, text and actions, rich title and message, style overrides, and close callbacks |
| `Progress` | `progress.rs` | ✅ | 600 ms width and color transitions in visible windows regardless of focus, rounded track edges and straight segment seams, RTL fills and capped stacks, color stops, two-color labels, CSS-style reversal, and static loading stripes under reduced motion |
| `Spin` | `spin.rs` | ✅ | Sized ring, custom color, mirrored RTL geometry, and a static ring under reduced motion. Fully clipped rings stop requesting frames. |
| `Loader` | `loader.rs` | ✅ | Staggered pulse, RTL positions, and loading over interactive content. The pulse stays active under reduced motion and resumes its timeline when it becomes visible. |
| `Skeleton` | `skeleton.rs` | ✅ | Text, rectangle, and circle variants with pixel or percentage dimensions, ellipses for unequal dimensions, RTL shimmer, animated pulse, static gradient under reduced motion, and no redraw requests while fully clipped |
| `HelpMark` | `help_mark.rs` | ◐ | Four preset sizes, the theme's `--g-help-mark-size` for the icon and hit area, and an explicit Rust override. Desktop popover and scoped mobile sheet, completed-click activation, configurable content, disabled state, and keyboard dismissal with focus return. Desktop content sizes to its intrinsic width within the native viewport. A rich popover keeps focus on its trigger when opened and follows it in Tab order. |
| `Hotkey` | `hotkey.rs` | ✅ | PC and Mac key parsing, scoped glyph ordering, light and dark views, and a single styled text run with Gravity's 20 px pill geometry |
| `ArrowToggle` | `arrow_toggle.rs` | ✅ | Directions, sizes, and 100 ms eased chevron rotation with a stable ID |

## Navigation

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Tabs` / `TabList` / `Tab` / `TabPanel` | `tabs.rs` | ✅ | Sizes, icon and label badges, fixed-width ellipsis, panel composition, directional roving keyboard focus, RTL layout and scroll reveal, and keyboard access to More. Rich title views appear in regular tabs, More rows, and the selected-only trigger. |
| `Breadcrumbs` | `breadcrumbs.rs` | ✅ | Items with icons, separators, measured collapse, keyboard-accessible ellipsis menu, RTL layout and text separators, and last-clickable rules |
| `Pagination` | `pagination.rs` | ✅ | First/Prev/Next, page window with ellipsis, known or unknown totals, mirrored RTL control order and spacing, compact mode, jump field, and opt-in mobile icon controls, final-page jump, and page-size sheet |
| `Accordion` | `accordion.rs` | ✅ | Solid/action views, directional chevrons and content-width start triggers, controlled or default single/multiple expansion, and custom summaries. Keyboard navigation reveals focused summaries inside a scrolling pane. A collapsing item returns focus to its enabled summary and can retain its details without taking up space. Arrow rotation takes 100 ms. |
| `Disclosure` | `disclosure.rs` | ✅ | Controlled and uncontrolled toggling, directional arrow and details alignment, keyboard-only focus ring, opt-in retained details, and custom Button summaries. Collapsing while focus is in the details returns it to an enabled summary. The 200 ms entry and 100 ms exit keep the full detail height in visible windows regardless of focus. Arrow rotation takes 100 ms. |
| `Stepper` | `stepper.rs` | ✅ | Outlined step buttons with step indicators, mirrored RTL order and default chevrons, disabled and active states, keyboard focus, press feedback, and title truncation |
| `Menu` / `MenuItem` | `menu.rs` | ✅ | Sizes, groups, dividers, item themes, icons, shortcuts, selected and disabled rows, roving keyboard focus with scroll reveal, RTL nested dropdowns with directional navigation and reversible branch transitions, window-anchored context menus with keyboard dismissal and focus return, and controlled or owned visibility with state retention when disabled |
| `ActionsPanel` | `actions_panel.rs` | ✅ | Brand bar, direction-aware note, actions and close button, grouped keyboard-accessible overflow, and optional measured overflow as width changes. Separate inline and overflow presentations and shared nested menus |

## Overlays

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Popup` | `popup.rs` | ✅ | 12 logical placements, ordered and automatic placement, fixed and pointer-relative anchors, viewport padding, optional ancestor clipping, optional arrow and focus scope, nested overlays, Escape/outside/focus-out dismissal, 100 ms entry and exit in visible windows regardless of focus, lifecycle events, fade-only reduced motion, and optional retained panel state |
| `Popover` | `popover.rs` | ✅ | Click or hover-and-keyboard trigger, open and close delays, safe-polygon pointer travel, ordered placement fallbacks and automatic side selection, optional modal focus scope, explicit initial and return focus, Escape/outside/focus-out dismissal, controlled visibility, open-only toggle, pointer rest, optional ancestor clipping, and optional retained content that preserves drafts while hidden |
| `Tooltip` | `tooltip.rs` | ◐ | Hover, focus and controlled visibility, directional rich content, ordered and automatic edge placement, offset axes, delayed pointer travel, pointer-leave dismissal after keyboard focus, and dismissal when an ancestor scrolls or the user presses Escape. Delay groups request dismissal of visible controlled neighbours even after the warm period ends. Web ARIA relationships are platform-specific. |
| `ActionTooltip` | `tooltip.rs` | ◐ | Anchored dark tooltip with directional title, shortcut and description, edge placement, a 500 ms hover delay shared within a toolbar, and dismissal when an ancestor scrolls. Web ARIA relationships are platform-specific. |
| `Modal` | `modal.rs` | ◐ | `sfx-veil` backdrop, centered panel, intrinsic sizing, nested wheel and keyboard scrolling, and draggable scrollbars on both axes. Scrollable panels fit the viewport without enforcing the theme's minimum width. Regular desktop panels honor the minimum when it exceeds the maximum. A dismissible backdrop closes on left, middle, or right mouse-down. Overflow starts at the logical edge and preserves its horizontal position when the viewport changes. The optional close button remains at the panel's inline end. The 150 ms fade and focus transfer run in visible windows regardless of focus. Mobile panels honor explicit width and height and slide by the resolved height. Retained mounting preserves edits and scroll offsets. Desktop opening scale is pending. |
| `Dialog` | `dialog.rs` | ✅ | Sized and fullscreen layouts, word-wrapped captions, mirrored RTL header and desktop footer, fixed header and custom footer during two-axis body scrolling, keyboard scrolling, loading and error states, focus restoration, dismissal reasons, transition lifecycle events, and optional retained child state |
| `Drawer` | `drawer.rs` | ✅ | Four edge placements, window or container anchoring, RTL resize rails, viewport-constrained sizes and resize callbacks, optional veil and focus trap, diagonal wheel scrolling and two-axis scrollbars, keyboard scrolling, Escape, 300 ms slide and lifecycle events in visible windows regardless of focus, and optional retained child state |
| `Sheet` | `sheet.rs` | ✅ | Bottom sheet with 300 ms slide and veil fade in visible windows regardless of focus, click dismissal on the settled veil, mouse drag dismissal that preserves the last movement through release pauses, draggable scrollbar mirrored in RTL, full-height mode, configurable initial and return focus, lifecycle events, and optional retained child state. Reduced-motion drags fade in proportion to visible height and return with a stationary fade. |
| `Toaster` / `Toast` | `toaster.rs` | ◐ | Independent or global hosts, scoped mobile stack default, mirrored RTL desktop placement, per-toast widths and borders, and 600 ms staged motion in visible windows regardless of focus. Entry motion and auto-hide start on first render. Hover over a toast or its nested popup pauses dismissal, and leaving restarts the full timer. Toasts support same-ID replacement and updates, fade-only reduced motion with a per-host override, rich body, action and icon views, nested popups, wrapped text and actions, and close-first keyboard order. Clicking Close or a dismissing action preserves the previously focused control. |
| `ColorPicker` | `color_picker.rs` | ✅ | Animated swatch activation, saturation, hue and optional opacity with dragging and arrow keys, mirrored RTL HEX(A)/RGB(A) fields, ordered edge fallbacks, focus-out dismissal, and controlled or default color and open state |
| `Palette` | `palette.rs` | ✅ | Text or icon cells, controlled or default selection, mirrored RTL rows, hover titles that close when their cell scrolls, and one Tab stop with directional arrow navigation and Enter/Space activation |
| `Overlay` | `overlay.rs` | ✅ | Parent-relative cover, centered content, base and float backgrounds, 100 ms linear fade with a stable ID, and pointer blocking until the cover is hidden |
| `Portal` | `overlay.rs` | ✅ | Mount content outside its source layout and clip, preserve theme and breakpoint scopes, disable portaling inline, and place children in an optional window-space container rectangle |

## Utilities

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Link` | `link.rs` | ✅ | Keyboard-visible focus with a 1 px outline offset, Tab and Enter, pointer activation, platform navigation for absolute destinations, cancellable default navigation, and caller-controlled visited colors |
| `Divider` | `divider.rs` | ✅ | Horizontal and vertical, custom color and thickness, content alignment, and stretching with auto-sized rows |
| `ControlLabel` | `control_label.rs` | ✅ | Natural label width in rows with room, first-line alignment for wrapping text, mirrored RTL placement, optional help mark, and label activation for custom controls |
| `ClipboardIcon` | `clipboard_button.rs` | ✅ | Copy, CopyCheck, and CopyXmark glyphs by status |
| `CopyToClipboard` | `copy_to_clipboard.rs` | ✅ | Status model + clipboard helper used by clipboard button/label |

## Not ported

* React hook APIs, `withEventBroker`, QA attributes, and i18n providers.
* Standalone components that require a mobile target. Shared components can preview their mobile variants in GPUI.

## Known GPUI limitations reflected in the port

* Button and Switch animate their colors. Popups, modals, drawers, and disclosures request frames
  during transitions. Loading stripes, spinners, skeletons, and arrows animate through GPUI.
  Button press scales its surface, text, and built-in icons. Embedded custom elements retain
  their own drawing geometry, and Modal opening scale is pending a GPUI subtree transform.
* Overlay animations shorten when reversed. Popup, Drawer, and Modal give their initial state
  a rendered frame, then start the transition. An interrupted transition keeps its lifecycle
  duration even when the visible motion settles sooner.
  Popup, Sheet, mobile Modal, and Toaster use
  Gravity's reduced-motion variants. The default preference follows macOS accessibility settings,
  and applications can override it with `set_motion_preference`.
* Pseudo-element borders and backgrounds use absolutely positioned overlays. Progress loading
  stripes follow the rounded track edge and keep the same phase as the translated fill. Loading
  stripes, Label shimmer, and FilePreview's spinner stop requesting frames when fully clipped.
* List, Select, Virtualizer, and the gallery share the Scroll Container's overlay thumb and nested
  wheel behavior.
  The Rust component accepts vertical, horizontal, or two-axis scrolling and an optional GPUI
  scroll handle. Modal, Drawer, and Sheet draw draggable rails.
  Modal, Dialog, and Drawer reserve space for each visible rail, mirror the
  vertical rail in RTL, and paint a themed corner when both axes overflow. Their rails and corner
  accept wheel input. Shared rails ease over seven-eighths of the usable viewport
  on click and repeat every 50 ms after a 500 ms hold. Leaving the pressed track part pauses
  further pages. On macOS, Option-click centers the thumb and starts a drag. Other scroll
  containers use GPUI’s wheel and trackpad scrolling.
  Rich inline content is composed with flex rows.
* FileDropZone infers MIME from filenames and the macOS type registry. It filters picker
  results after selection and can evaluate extensions during drag preview.
  The `useDropZone` gallery story uses GPUI's native file drag events. Browser text drops
  require platform drag data that GPUI does not expose.
* Tooltip and ActionTooltip triggers support keyboard focus and Escape dismissal. Hover stays
  active while a held pointer moves within the anchor. GPUI does not expose the web's accessible
  name and description relationships.
* HelpMark and hover-triggered Popover stay open while a held pointer moves within the anchor.
  An active GPUI drag clears popup hover.
* The explicit Text wrapping modes measure the visible line after collapsing trailing spaces
  when appropriate. TextArea lets trailing spaces hang at soft wraps in ordinary left-to-right
  paragraphs and paints the end-of-row caret at the visible text edge. Raw GPUI text can still
  wrap earlier at an exact width because its line-break calculation includes trailing spaces.
* At shared edges between opposite-direction text runs, the editor uses the paragraph direction
  to choose a caret position and resolve pointer hits.
* Readable Text, Label captions, and Link captions support pointer selection and Copy. Buttons
  suppress text selection within their content. Copy preserves source line breaks and whitespace
  according to the text's wrapping mode and excludes visual wraps and generated ellipses.
* Grid supports fixed, percentage, fractional, intrinsic, and `minmax()` tracks. Parent-derived
  sizes preserve percentage minima on fractional tracks and named spans with a fixed row height.
  Implicit auto rows stretch into definite height and follow start and center alignment.
  Parent-derived rows resolve percentage minimums on auto tracks and space-between on partial
  fractions. Content-driven rows measure mixed fixed and percentage spans across the full cell
  width. This includes proportional columns with competing percentage minimums and auto columns
  whose minimum and preferred widths match. Spans can still differ when the active percentage
  minimum changes as the grid resizes or intrinsic minimum and preferred widths differ.
* Gravity overlays support nesting through their shared drawing pass. Raw GPUI
  `deferred(...)` containers still cannot host these overlays.
* The port tracks input modality per window for Button, Checkbox, Radio, Switch, Card, Select,
  HelpMark, ColorPicker, and List reorder grips. Other components use GPUI’s regular focus styling.

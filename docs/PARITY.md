# Porting parity

Status of the Gravity UI → GPUI port. The port tracks `@gravity-ui/uikit` **v8.3.0**
(the checkout in `../uikit`).

Legend: ✅ ported & visually verified (light + dark) · ◐ ported with documented web-only
deviations · ⬜ not ported.

Every component below is implemented in `crates/uikit/src/components/`, has a gallery section in
`crates/gallery/src/sections/`, reference screenshots under `reference/<component>/` and, for the
QA-verified families, side-by-side montages in `reference/compare/`. Module-level docs in the
source carry the exact Gravity files, CSS class blocks and deviations.

## Foundations

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| Design tokens (`--g-*`) | `theme/tokens.rs` | ✅ | Generated from Gravity's compiled theme CSS: 449 colour tokens × light/dark, 21 text variants, radii, fonts |
| `ThemeProvider`, light/dark themes | `theme/mod.rs` | ✅ | `Theme` global, `ThemeMode`, OS appearance following; high-contrast themes not ported |
| `Text` | `typography.rs` | ✅ | All 21 variants, all 32 text colours, accent weights, ellipsis, line-clamp, decorations |
| `Icon` | `icons.rs` | ✅ | Complete `@gravity-ui/icons` set (809 icons); painted directly so `currentColor` inheritance works |
| `Layout` (`Box`, `Row`, `Col`, `Flex`, `Container`) | `layout.rs` | ◐ | Thin conveniences: `Flex::row/column`, `Container`, `LayoutBox` (renamed to avoid `std::boxed::Box`) |
| `text()` utility | `typography::TextStyled` | ✅ | Apply any text variant to any GPUI element |

## Inputs

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Button` | `button.rs` | ✅ | 22 views, 5 sizes, 14 pins, selected/disabled/loading stripes, start/end icons, focus ring |
| `Checkbox` | `checkbox.rs` | ✅ | `s`/`m`/`l`, checked/indeterminate, label, focus + Space activation |
| `Radio` | `radio.rs` | ✅ | Controlled, sizes, focus |
| `RadioGroup` | `radio_group.rs` | ✅ | Options, direction, disabled state |
| `SegmentedRadioGroup` | `segmented_radio_group.rs` | ✅ | Button-group skin with selected brand tint |
| `Switch` | `switch.rs` | ✅ | Sizes, checked/disabled/loading |
| `TextInput` | `text_input.rs` | ✅ | Real editing state: cursor, selection, clipboard, IME, key bindings (`text_input::init`), sizes `xs`–`xl`, views, clear/addons, hint/error |
| `TextArea` | `text_input.rs` | ✅ | Multiline, rows, auto-grow |
| `PasswordInput` | `text_input.rs` | ✅ | Reveal toggle |
| `NumberInput` | `number_input.rs` | ✅ | Steppers, min/max/step, formatting, sizes |
| `PinInput` | `pin_input.rs` | ✅ | Cells, masked, keyboard navigation/paste |
| `Slider` | `slider.rs` | ✅ | Single/range, marks, tooltip display, keyboard, error/disabled |
| `Select` | `select.rs` | ✅ | Single/multiple, filterable, groups, sizes, clear/counter, hint/error, keyboard; no virtualization (docs) |
| `ClipboardButton` | `clipboard_button.rs` | ✅ | Copy + success/error feedback |
| `FileDropZone` | `file_drop_zone.rs` | ✅ | Drop handling wired through GPUI file-drop events where available |
| `FilePreview` | `file_preview.rs` | ✅ | 10 file types, image preview via `img()` for local paths, actions, selected/compact views; remote URLs render a type placeholder (no image loader dependency) |

## Data display

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Card` | `card.rs` | ✅ | Views, themes, types (action/selection), focusable/clickable |
| `Label` (tag/badge) | `label.rs` | ✅ | Sizes `2xs`–`m`, 8 themes, default/copy/close/info types, value, interactive |
| `Avatar` | `avatar.rs` | ✅ | Sizes `3xs`–`xl`, themes, views, shapes, borders, initials/icon/local image |
| `AvatarStack` | `avatar_stack.rs` | ✅ | Overlap, max/total, counter/dots more variants, clickable more |
| `User` | `user.rs` | ✅ | Avatar + name/description, sizes, themes |
| `UserLabel` | `user_label.rs` | ✅ | List-sized identity row, closable |
| `DefinitionList` | `definition_list.rs` | ✅ | Rows with copy buttons, responsive names |
| `List` / `ListItemView` | `list.rs` | ✅ | Rows with icon/title/description/end content, selection, sizes |
| `Toc` | `toc.rs` | ✅ | Nested items, active value, on-update |
| `Table` | `table.rs` | ◐ | Library extension (Gravity's table lives in `@gravity-ui/table`): columns/rows, alignment, striping, selection, hover |
| `PlaceholderContainer` | `placeholder_container.rs` | ✅ | Sizes, direction, align, actions |

## Feedback

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Alert` | `alert.rs` | ✅ | Themes, filled/outlined views, sizes, actions, close |
| `Progress` | `progress.rs` | ✅ | Themes, sizes, stacked/text/loading variants |
| `Spin` | `spin.rs` | ✅ | Sizes, custom colour, animated ring |
| `Loader` | `loader.rs` | ✅ | Spinner around content |
| `Skeleton` | `skeleton.rs` | ✅ | Text/rect/circle shimmers via custom paint animation |
| `HelpMark` | `help_mark.rs` | ◐ | Gravity look; the tooltip content uses GPUI's native tooltip view |
| `Hotkey` | `hotkey.rs` | ✅ | PC/Mac key parsing + display, light/dark views, single inline surface |
| `ArrowToggle` | `arrow_toggle.rs` | ✅ | Directions, sizes, animated rotation |

## Navigation

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Tabs` / `TabList` / `Tab` / `TabPanel` | `tabs.rs` | ✅ | Sizes, counters, icons, panels, keyboard; no animated indicator/More-collapse (documented) |
| `Breadcrumbs` | `breadcrumbs.rs` | ✅ | Items with icons, separators, max-items collapse, last-clickable rules |
| `Pagination` | `pagination.rs` | ✅ | First/Prev/Next, page window with ellipsis, compact mode, sizes; no page-size select |
| `Accordion` | `accordion.rs` | ✅ | Solid/action views, single/multiple, sizes, arrow toggles |
| `Disclosure` | `disclosure.rs` | ✅ | Sizes, open state, disabled |
| `Stepper` | `stepper.rs` | ✅ | Steps with numbers/icons, views, sizes, custom separators |
| `Menu` / `MenuItem` | `menu.rs` | ✅ | Sizes, groups, dividers, item themes, icons, shortcuts, selected/disabled, keyboard; `DropdownMenu` + `MenuTrigger` on the Popup primitive; no nested submenus (GPUI limitation) |
| `ActionsPanel` | `actions_panel.rs` | ✅ | Brand bar, note, actions, overflow menu, close; deterministic overflow (no runtime measuring) |

## Overlays

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Popup` | `popup.rs` | ✅ | Deferred/anchored floating panel, 12 placements, Gravity arch arrow, outside-click/Escape dismissal, focus handling |
| `Popover` | `popover.rs` | ✅ | Trigger + content convenience |
| `Tooltip` | `tooltip.rs` | ✅ | Gravity tooltip surface on GPUI's native tooltip view |
| `Modal` | `modal.rs` | ✅ | `sfx-veil` backdrop, centered panel, Escape/backdrop dismiss, focus return |
| `Dialog` | `dialog.rs` | ✅ | Header/body/footer with Gravity button views |
| `Drawer` | `drawer.rs` | ✅ | Left/right placements, overlay, Escape |
| `Sheet` | `sheet.rs` | ✅ | Bottom sheet adapted to desktop |
| `Toaster` / `Toast` | `toaster.rs` | ✅ | Variants, titles/descriptions, actions, auto-dismiss timers, stacking |
| `ColorPicker` | `color_picker.rs` | ✅ | Swatch trigger + inline palette + hex input |
| `Palette` | `palette.rs` | ✅ | Selectable swatch grid |
| `Overlay` / `Portal` | `overlay.rs` | ✅ | Internal primitives used by modal/drawer/toaster |

## Utilities

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Link` | `link.rs` | ✅ | Desktop: `on_click` instead of `href` |
| `Divider` | `divider.rs` | ✅ | Horizontal/vertical, alignment, content |
| `ControlLabel` | `control_label.rs` | ✅ | Form label wrapper with optional help mark |
| `CopyToClipboard` | `copy_to_clipboard.rs` | ✅ | Status model + clipboard helper used by clipboard button/label |

## Not ported

* Web-only infrastructure: `Portal`/`Overlay` as public API (internal only), `use*` hooks,
  `withEventBroker`, QA attributes, i18n providers, `ThemeProvider` DOM mechanics.
* Mobile-only components (`src/components/mobile`) — no mobile target.
* High-contrast themes (`light-hc` / `dark-hc`) — the token generator can emit them; only the API
  and verification are missing (tracked as future work).
* `FilePreview` mobile actions sheet and mobile fullscreen image preview (removed upstream in v8.2).

## Known GPUI limitations reflected in the port

* No CSS transitions/gradients: hover/active states switch instantly; the animated visuals that
  matter (loading stripes, spinners, skeleton shimmer, arrow toggle) are painted with
  `gpui::Animation` + custom paint.
* No `::before`/`::after`: pseudo-element borders/backgrounds are absolutely-positioned overlay
  elements inside the component.
* No `overflow: scroll` chrome, text selection or inline text layout; rich inline content is
  composed with flex rows.
* `deferred(...)` cannot nest inside another deferred draw, so a `Popup` (Menu/Select) cannot be
  opened from inside a Modal/Drawer.
* Focus-visible is not exposed by GPUI 0.2.2; focus rings show whenever an element is focused.

# Porting parity

Status of the Gravity UI → GPUI port, component by component. The port targets
`@gravity-ui/uikit` **v8.3.0** (the checkout in `../uikit`).

Legend: ✅ ported & visually verified · 🚧 in progress · ⬜ not started · ◐ partial/deviation

## Foundations

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| Design tokens (`--g-*`) | `theme/tokens.rs` | ✅ | Generated from Gravity's compiled theme CSS: 449 colour tokens × light/dark, typography, radii |
| `ThemeProvider`, light/dark themes | `theme/mod.rs` | ✅ | `Theme` global, `ThemeMode`, OS appearance following; high-contrast themes not ported |
| `Text` | `typography.rs` | ✅ | All 21 variants, all text colours, accent weights, ellipsis/line-clamp |
| `Icon` | `icons.rs` | ✅ | Complete `@gravity-ui/icons` set (809 icons) via typed `IconName` |
| Layout (`Box`, `Row`, `Col`, `Flex`, `Container`) | `layout.rs` | ✅ | Thin GPUI wrappers kept for parity |
| `Theme` type-scale utilities (`text()`) | `typography::TextStyled` | ✅ | Apply any text variant to any GPUI element |

## Inputs

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Button` | `components/button.rs` | ✅ | 22 views, 5 sizes, 14 pins, selected/disabled/loading, icons, focus ring |
| `Checkbox` | `components/checkbox.rs` | 🚧 | |
| `Radio` | `components/radio.rs` | 🚧 | |
| `RadioGroup` | `components/radio_group.rs` | 🚧 | |
| `SegmentedRadioGroup` | `components/segmented_radio_group.rs` | 🚧 | |
| `Switch` | `components/switch.rs` | 🚧 | |
| `TextInput` | `components/text_input.rs` | 🚧 | Real editing state (cursor, selection, clipboard, IME) |
| `TextArea` | `components/text_input.rs` | 🚧 | |
| `PasswordInput` | `components/text_input.rs` | 🚧 | |
| `NumberInput` | `components/number_input.rs` | 🚧 | |
| `PinInput` | `components/pin_input.rs` | 🚧 | |
| `Slider` | `components/slider.rs` | 🚧 | |
| `Select` | `components/select.rs` | 🚧 | Depends on the overlay `Popup` primitive |
| `ClipboardButton` | `components/clipboard_button.rs` | 🚧 | |
| `FileDropZone` | `components/file_drop_zone.rs` | 🚧 | |
| `FilePreview` | `components/file_preview.rs` | 🚧 | |

## Data display

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Card` | `components/card.rs` | 🚧 | |
| `Label` (tag/badge) | `components/label.rs` | 🚧 | |
| `Avatar` | `components/avatar.rs` | 🚧 | |
| `AvatarStack` | `components/avatar_stack.rs` | 🚧 | |
| `User` | `components/user.rs` | 🚧 | |
| `UserLabel` | `components/user_label.rs` | 🚧 | |
| `DefinitionList` | `components/definition_list.rs` | 🚧 | |
| `List` / `ListItemView` | `components/list.rs` | 🚧 | |
| `Toc` | `components/toc.rs` | 🚧 | |
| `Table` | `components/table.rs` | 🚧 | Not part of `uikit` (lives in `@gravity-ui/table`); our own extension in Gravity style |
| `PlaceholderContainer` | `components/placeholder_container.rs` | 🚧 | |

## Feedback

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Alert` | `components/alert.rs` | 🚧 | |
| `Progress` | `components/progress.rs` | 🚧 | |
| `Spin` | `components/spin.rs` | 🚧 | |
| `Loader` | `components/loader.rs` | 🚧 | |
| `Skeleton` | `components/skeleton.rs` | 🚧 | |
| `HelpMark` | `components/help_mark.rs` | 🚧 | |
| `Hotkey` | `components/hotkey.rs` | 🚧 | |
| `ArrowToggle` | `components/arrow_toggle.rs` | 🚧 | |

## Navigation

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Tabs` / `TabList` / `Tab` / `TabPanel` | `components/tabs.rs` | 🚧 | |
| `Breadcrumbs` | `components/breadcrumbs.rs` | 🚧 | |
| `Pagination` | `components/pagination.rs` | 🚧 | |
| `Accordion` | `components/accordion.rs` | 🚧 | |
| `Disclosure` | `components/disclosure.rs` | 🚧 | |
| `Stepper` | `components/stepper.rs` | 🚧 | |
| `Menu` / `MenuItem` | `components/menu.rs` | 🚧 | Depends on the overlay `Popup` primitive |
| `ActionsPanel` | `components/actions_panel.rs` | 🚧 | |

## Overlays

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Popup` | `components/popup.rs` | 🚧 | Floating panel primitive other components build on |
| `Popover` | `components/popover.rs` | 🚧 | |
| `Tooltip` | `components/tooltip.rs` | 🚧 | Built on GPUI's native tooltip view |
| `Modal` | `components/modal.rs` | 🚧 | |
| `Dialog` | `components/dialog.rs` | 🚧 | |
| `Drawer` | `components/drawer.rs` | 🚧 | |
| `Sheet` | `components/sheet.rs` | 🚧 | |
| `Toaster` / `Toast` | `components/toaster.rs` | 🚧 | |
| `Portal` / `Overlay` | `components/overlay.rs` | 🚧 | Internal primitives |
| `ColorPicker` | `components/color_picker.rs` | 🚧 | |
| `Palette` | `components/palette.rs` | 🚧 | |

## Utilities

| Gravity | GPUI module | Status | Notes |
| --- | --- | --- | --- |
| `Link` | `components/link.rs` | 🚧 | Desktop: `on_click` instead of `href` |
| `Divider` | `components/divider.rs` | 🚧 | |
| `ControlLabel` | `components/control_label.rs` | 🚧 | Form label wrapper |
| `CopyToClipboard` | `components/copy_to_clipboard.rs` | 🚧 | |

## Intentionally not ported (web-only)

* `Portal`/`Overlay` as public API — implemented internally for overlays.
* Mobile-only components (`src/components/mobile`) — no mobile target.
* `use*` hooks (React-specific); their behaviour is folded into components where relevant.
* `withEventBroker`, QA attributes, i18n providers — web concerns.
* High-contrast theme variants (`light-hc`, `dark-hc`) — planned; the token generator already
  reads the hc stylesheet, only API/tests are missing.

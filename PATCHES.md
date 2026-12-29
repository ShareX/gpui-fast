# ShareX patches for GPUI Fast

ShareX builds the `sharex` branch (merged with upstream `v0.1.25`, [`d22aa86`](https://github.com/ShareX/gpui-fast/commit/d22aa86)): `gpui-fast` `0.1.25+sharex.1`, `gpui-fast-linux` `0.1.25+sharex.1`, `gpui-fast-windows` `0.1.25+sharex.2`, `gpui-fast-macos` `0.1.25+sharex.1`, and AccessKit's `accesskit_atspi_common` `0.21.2+sharex.1`. `ShareX-Rust` pins a commit of it with the `rev` of those five `[patch.crates-io]` entries in its `Cargo.toml`. (`gpui-fast-apple` is no longer patched under `sharex/`, because GPUI Fast `0.1.23` ships all of ShareX's Apple fixes upstream. `gpui-fast-wgpu` is no longer patched under `sharex/`, because GPUI Fast `0.1.24` ships patch 24 / `#266` upstream. GPUI Fast `0.1.24` also ships patch 23 / `#268` upstream; `gpui-fast-windows` remains packaged for patches 25 and 27. GPUI Fast `0.1.25` ships patches 7 / `#303`, 11 / `#302`, and creation-time `_NET_WM_USER_TIME = 0` from patch 9 / `#305`.)

## At a glance

Eighteen carried patches (10 Linux, 2 Core, 2 Windows, 2 macOS on top of upstream `v0.1.25`, and 2 AT-SPI on top of AccessKit `accesskit_atspi_common` `0.21.2`), plus five `v0.1.22` patches dropped in `v0.1.23`, two `v0.1.23` backports dropped in `v0.1.24`, and two Linux patches dropped in `v0.1.25` (with patch 9 narrowed to its KWin activation fix).

| # | Where | What was wrong | ShareX-Rust issue | Commits | Upstream |
|---|---|---|---|---|---|
| 1 | Linux | With more than one input seat, windows ignored the keyboard and mouse | none (Zed 66735) | [`61cae97`](https://github.com/ShareX/gpui-fast/commit/61cae97) | Known Zed issue |
| 2 | Linux | Dragged text and links (not files) could not be dropped | #436 | [`ecd2676`](https://github.com/ShareX/gpui-fast/commit/ecd2676) | Not proposed |
| 3 | Linux | Large, late or repeated file drops were cut short or lost | #254 | [`8322457`](https://github.com/ShareX/gpui-fast/commit/8322457) | Not proposed yet |
| 4 | Linux | An image dragged from a browser came without the image | #1255 | [`9a49021`](https://github.com/ShareX/gpui-fast/commit/9a49021) | Not proposed |
| 5 | Linux | Files could not be dragged out of a window (X11), or only with GPUI's own gesture | #422 | [`41dd295`](https://github.com/ShareX/gpui-fast/commit/41dd295) | Not proposed |
| 6 | X11 | A maximized or full screen window had no restore size to save | #803 | [`77f7e50`](https://github.com/ShareX/gpui-fast/commit/77f7e50) | Not proposed yet |
| 8 | Wayland | A second copy of the app could not bring the first one forward | #1427 | [`9ffca32`](https://github.com/ShareX/gpui-fast/commit/9ffca32) | Not proposed |
| 9 | X11 | Windows opened with `focus: false` refused explicit `activate()` on KWin because `_NET_WM_USER_TIME` stayed `0` | #1338 | [`5e6b995`](https://github.com/ShareX/gpui-fast/commit/5e6b995) | Creation-time `0` upstreamed in `v0.1.25` (`#305`); activation delete still fork-only |
| 12 | Linux | A drop was lost when the next drag started before its data came | #1384 | [`2cf27a6`](https://github.com/ShareX/gpui-fast/commit/2cf27a6) | Not proposed: builds on patches 2 and 3 |
| 13 | Wayland | A window could not be given a maximum size, or a new minimum once open | #1705 | [`14e1ff8`](https://github.com/ShareX/gpui-fast/commit/14e1ff8) | Not proposed |
| 15 | Linux (AT-SPI) | Combo boxes and submenus reported no expanded state to screen readers | #1226 | [`cee246c`](https://github.com/ShareX/gpui-fast/commit/cee246c) | Can go upstream to AccessKit as it is; not proposed yet |
| 16 | Linux (AT-SPI) | A combo box's value (the item it shows) didn't reach screen readers | #1226 | [`4d763d3`](https://github.com/ShareX/gpui-fast/commit/4d763d3) [`e62d65c`](https://github.com/ShareX/gpui-fast/commit/e62d65c) | Can go upstream to AccessKit; not proposed yet |
| 18 | All (core) | Resolving GPUI Kit's sentinel uninstalled font spammed `failed to load font` warnings | #1853 | [`0eb0f2a`](https://github.com/ShareX/gpui-fast/commit/0eb0f2a) | Not proposed: GPUI Kit sentinel-specific |
| 21 | macOS | Popup and menu panels opened at the parent window's level instead of pop-up menu level (101), so floating windows covered them | #1908 | [`2673828`](https://github.com/ShareX/gpui-fast/commit/2673828) | Not proposed yet |
| 22 | macOS | A stale mouse move could displace the native file drag target | #1921 | [`8625f64`](https://github.com/ShareX/gpui-fast/commit/8625f64) | Not proposed yet |
| 25 | Windows | After the pointer had been over a popup shown beyond its window (the Tools grid), the window could miss the pointer coming back from another window, and kept that window's cursor (the region capture's crosshair) | none (reported 2026-12-25) | [`3657aff`](https://github.com/ShareX/gpui-fast/commit/3657aff) | Not proposed yet; upstream `main` has the same code |
| 26 | All (core) | The tooltip of an element in a popup shown beyond its window (the color picker) was drawn behind the popup | none (reported 2026-12-26) | [`2d0838d`](https://github.com/ShareX/gpui-fast/commit/2d0838d) | Not proposed yet; upstream `main` has the same code |
| 27 | Windows | Opening a fullscreen window logged spurious `ERROR: The operation completed successfully. (0x00000000)` errors from `RemovePropW("NonRudeHWND")` | none (reported 2026-12-30) | [`0814bc4`](https://github.com/ShareX/gpui-fast/commit/0814bc4) | Proposed upstream ([longbridge/gpui-fast#319](https://github.com/longbridge/gpui-fast/pull/319)) |

Not patches: [`69fbd15`](https://github.com/ShareX/gpui-fast/commit/69fbd15) (rebase onto upstream `v0.1.23`), [`7afa563`](https://github.com/ShareX/gpui-fast/commit/7afa563), [`dc78034`](https://github.com/ShareX/gpui-fast/commit/dc78034) and [`75ddc89`](https://github.com/ShareX/gpui-fast/commit/75ddc89) only package, lock, or configure standalone test dev-dependencies for the `sharex/` crates.

### Upstreamed in GPUI Fast `v0.1.25` (dropped from the fork)

| Old # | Where | What was upstreamed | Where in `v0.1.25` |
|---|---|---|---|
| 7 | X11 | Open `PopUp` override-redirect windows at their exact bounds (`#303`; managed windows keep upstream's 2 px offset) | `crates/gpui_platform_linux/src/fast/x11_popup_position.rs`, `linux/x11/window.rs` |
| 11 | Linux | Send pinch deltas relative to the previous update (`#302`) | `crates/gpui_platform_linux/src/fast/pinch.rs`, `linux/wayland/client.rs`, `linux/x11/client.rs` |
| 9 (partial) | X11 | Set `_NET_WM_USER_TIME = 0` at creation for managed windows opened with `focus: false` (`#305`); deleting it once in `X11Window::activate` for KWin remains carried | `crates/gpui_platform_linux/src/fast/x11_open_unfocused.rs`, `linux/x11/window.rs` |

### Upstreamed in GPUI Fast `v0.1.24` (dropped from the fork)

| Old # | Where | What was upstreamed | Where in `v0.1.24` |
|---|---|---|---|
| 23 | Windows | Defer a frame request from a window that cannot be presented (`#268`) | `crates/gpui_platform_windows/src/fast/frame_schedule.rs`, `fast/minimize_restore.rs`, `platform.rs`, `window.rs` |
| 24 | Linux (renderer) | Check the present mode when a renderer moves to a new surface (`#266`) | `crates/gpui_renderer_wgpu/src/fast/composition.rs`, `wgpu_renderer.rs` |

### Upstreamed in GPUI Fast `v0.1.23` (dropped from the fork)

| Old # | Where | What was upstreamed | Where in `v0.1.23` |
|---|---|---|---|
| 10 | All (core) | Dropping files sets `last_input_modality` to `InputModality::Mouse` (`#1441`) | `crates/gpui/src/window.rs` (`Window::dispatch_event`) |
| 14 | Windows | Quitting frees popup `HOSTS` while thread locals are still alive (`#1720`) | `crates/gpui_platform_windows/src/fast/popup_host/mod.rs` (`platform_stopped`), `platform.rs` |
| 17 | Windows | Drop target revocation is tracked with `drop_target_revoked` so close/destroy does not double-revoke (`#1853`) | `crates/gpui_platform_windows/src/fast/teardown.rs` (`revoke_drop_target`), `window.rs` |
| 19 | macOS / Apple | Metal nil-drawable frames return `DrawOutcome::NoDrawable` and retry (`#1781`) | `crates/gpui_platform_apple/src/metal_renderer.rs`, `crates/gpui_platform_macos/src/fast/missed_present.rs`, `window.rs` |
| 20 | All (core) | Frame presentation retry counter and `RequestFrameOptions::require_presentation` (`#1781`) | `crates/gpui/src/fast/present_retry.rs` (`PresentRetry`) |

To check this list against the branch: `git log --no-merges v0.1.25..sharex`. A new patch gets a row here and under Details, in the same push.

## How the branch is built

The branch `sharex` is `ShareX/gpui-fast` merged with upstream `v0.1.25` (`d22aa86`) plus the carried patches below, in `crates/gpui`, `crates/gpui_platform_linux`, `crates/gpui_platform_windows`, `crates/gpui_platform_macos`, and `sharex/accesskit_atspi_common`. Upstream `v0.1.23` renamed the platform crates from `gpui_linux` and `gpui_macos` to `gpui_platform_linux` and `gpui_platform_macos`.

`sharex/gpui-fast-linux/Cargo.toml` is the manifest ShareX builds: package `gpui-fast-linux`, version `0.1.25+sharex.1` (build metadata, so GPUI Fast's `^0.1.25` still matches; raise N with each change), the published `0.1.25` dependencies (including `zed-xim = "0.3.0"` from upstream `#284`, plus standalone dev-dependencies), and `[lib] path` pointing at `../../crates/gpui_platform_linux/src/gpui_platform_linux.rs`. `ShareX-Rust` pins it with `[patch.crates-io] gpui-fast-linux = { git = "https://github.com/ShareX/gpui-fast", rev = "<sha>" }`. Build and test it on its own with `cargo test --manifest-path sharex/gpui-fast-linux/Cargo.toml --lib --locked`.

`sharex/gpui-fast/Cargo.toml` is the same for GPUI Fast's core crate: package `gpui-fast`, version `0.1.25+sharex.1`, the published `0.1.25` manifest with `[lib] path` pointing at `../../crates/gpui/src/gpui.rs`, `build = "../../crates/gpui/build.rs"`, and a `src` symlink to `../../crates/gpui/src`. Build and test it with `cargo test --manifest-path sharex/gpui-fast/Cargo.toml --lib --features test-support --locked`.

`sharex/gpui-fast-windows/Cargo.toml` packages GPUI Fast's Windows platform crate: package `gpui-fast-windows`, version `0.1.25+sharex.2`, the published `0.1.25` manifest with `[lib] path` pointing at `../../crates/gpui_platform_windows/src/gpui_platform_windows.rs`. Its build script is `sharex/gpui-fast-windows/build.rs`, the crate's own with the resources read from `../../crates/gpui_platform_windows/resources` (a symlink would be a plain file in a Windows checkout), so the application manifest is still embedded unless the host turns on `windows-manifest-provided-by-host`. Build it on Windows with `cargo build --manifest-path sharex/gpui-fast-windows/Cargo.toml --lib --locked`.

`sharex/gpui-fast-macos/Cargo.toml` packages GPUI Fast's macOS platform crate: package `gpui-fast-macos`, version `0.1.25+sharex.1`, the published `0.1.25` manifest with `[lib] path` pointing at `../../crates/gpui_platform_macos/src/gpui_platform_macos.rs`. Because patches 19 and 20 (`PresentRetry` and `DrawOutcome`) are now upstream in published `gpui-fast` and `gpui-fast-apple`, `gpui-fast-macos` depends directly on `^0.1.25` without local `[patch.crates-io]` overrides. Build and test it on macOS with `cargo test --manifest-path sharex/gpui-fast-macos/Cargo.toml --lib --locked`.

`sharex/accesskit_atspi_common` is a crate GPUI Fast's Linux backend pulls in through `accesskit_unix` `0.24.2`: the published `accesskit_atspi_common` `0.21.2` sources (with AccessKit's license files), versioned `0.21.2+sharex.1` in its own workspace root, with patches 15 and 16 marked `ShareX patch (ShareX-Rust #1226)` (and `sharex_tests` updated to `accesskit_consumer::FullNodeId`). Build and test it with `cargo test --manifest-path sharex/accesskit_atspi_common/Cargo.toml --locked`. Drop it when an `accesskit_unix` version used by GPUI Fast ships these fixes.

Do not push `main` or any `v*` tag of this repository: a tag starts the publish workflow.

## How each patch moved to `v0.1.23`

Because upstream renamed `crates/gpui_linux` to `crates/gpui_platform_linux` and `crates/gpui_macos` to `crates/gpui_platform_macos`, the Linux and macOS patches were ported onto the new paths and verified with `cargo test`:

| Patch | Port notes for `v0.1.23` |
|---|---|
| Sentinel font warning (#1853) | Clean port to `crates/gpui/src/text_system.rs` and `fast/text.rs` |
| AT-SPI `expanded`, `has-popup`, `valuetext` (#1226) | Ported onto `accesskit_atspi_common` `0.21.2`; `sharex_tests` updated from `accesskit_consumer::NodeId` to `accesskit_consumer::FullNodeId` (`e62d65c`) |
| macOS popup level (#1908) & native file drags (#1921) | Ported to `crates/gpui_platform_macos` |
| Stay on first Wayland seat (zed#66735) | Ported to `crates/gpui_platform_linux/src/linux/wayland/client.rs` |
| External drops (#436) & file list / INCR hardening (#254) | Ported `LinuxCommon::foreground_executor.background_executor()` API change in `wayland/client.rs`, kept `filedescriptor` under `#[cfg(feature = "wayland")]` in `read_fd_limited`, and kept `http_client::Url` removed once `XDND_DATA` uses `external_drop::local_file_paths` |
| Extra type (#1255), file drag out (#422), X11 restore bounds (#803), override-redirect placement (#1438), Wayland activation (#1427), X11 `focus: false` (#1338), pinch deltas (#1592), late drops (#1384), Wayland min/max size (#1705) | Ported to `crates/gpui_platform_linux`; verified with default, `--no-default-features --features x11`, and `--no-default-features --features wayland` builds |

## Details

### Linux patches (`gpui-fast-linux`, `sharex/gpui-fast-linux`)

| Patch | What and why | Upstream |
|---|---|---|
| Stay on the first Wayland seat (`crates/gpui_platform_linux/src/linux/wayland/client.rs`, lines marked `ShareX patch: zed#66735`) | With more than one `wl_seat`, the client moved its pointer and keyboard to the last seat offered, so its windows ignored the user's keyboard and mouse. It now binds the first seat the registry lists (`adopt_seat`) and ignores the others, at startup and later. Not handled: if that first seat is removed while the app runs, it does not move to another one until the app restarts | Zed issue 66735 |
| Text and other non-file drops (`crates/gpui_platform_linux/src/linux/external_drop.rs`, new; lines marked `ShareX patch: #436` in `crates/gpui_platform_linux/src/gpui_platform_linux.rs`, `linux.rs`, `x11/client.rs`, `wayland/client.rs` and `wayland/clipboard.rs`) | GPUI reports dropped files only. An app calls `gpui_platform_linux::external_drop::set_handler` with the MIME types it takes and the windows that take them; a drag over one of those windows with no local files (`text/uri-list` missing or containing no `file:` URI) that offers one of the types goes to that handler (`Entered`, `Moved`, `Exited`, `Dropped`). Local file URI parsing (`external_drop::local_file_paths`) trims lines, skips `#` comments, requires the `file` scheme before `to_file_path()`, and rejects interior NUL bytes | Not proposed: upstream would want a cross-platform drop type in `gpui`. ShareX-Rust #436 |
| Whole, late and repeated file drops (lines marked `ShareX patch: #254` in `crates/gpui_platform_linux/src/linux/platform.rs`, `x11/client.rs` and `wayland/client.rs`) | Upstream read at most 4 KiB of an X11 file list (`bytes_after` ignored). X11 drag data now reads whole up to 64 MiB including `INCR` chunked transfers (`XDND_MAX_DATA`), allocates per-request `_SHAREX_XDND_DATA_<n>` properties capped at `XDND_MAX_PROPERTIES` (16) with `XDND_DROP_TIMEOUT` (5s) expiry, and tracks drops that arrive before the data completes on both X11 and Wayland. Wayland pipe creation uses fallible `Pipe::new()` and bounded `read_fd_limited` (with `filedescriptor` gated under `feature = "wayland"`) | Not proposed yet. ShareX-Rust #254 |
| A second type with a handler drop (`set_handler_with_extra` in `external_drop.rs`; lines marked `ShareX patch: #1255` there and in `x11/client.rs` and `wayland/client.rs`) | Reads the first offered extra MIME type (e.g., an image alongside a browser link) and delivers it in `ExternalDropEvent::Entered { extra, .. }`; missing, refused, or empty extra reads fall back to delivering the primary type alone | Not proposed: builds on #436. ShareX-Rust #1255 |
| Dragging files out of a window (`file_drag.rs` and `x11/drag_source.rs`, new; lines marked `ShareX patch: #422` across `gpui_platform_linux.rs`, `linux.rs`, `x11.rs`, `x11/client.rs`, `x11/window.rs`, `wayland/client.rs`, `wayland/window.rs`) | Lets an app start an outbound `text/uri-list` drag via `file_drag::start(window, paths, actions, on_end)` on both Wayland and X11 (`XdndSource`), forwarding XInput release events to `fast::x11_pointer_exit::released`, guarding release/proxy-action checks, timing out only while awaiting status/finished, and cancelling on `SelectionClear` or released motion | Not proposed. ShareX-Rust #422 |
| X11 restore bounds (`x11/restore.rs`, new; lines marked `ShareX patch: #803` in `x11.rs` and `x11/window.rs`) | Reports `WindowBounds::Maximized(restore)` and `WindowBounds::Fullscreen(restore)` with the last normal geometry across WM configure / `_NET_WM_STATE` orderings, and calls the moved callback on fullscreen changes | Not proposed yet. ShareX-Rust #803 |
| Activate a window with another process's token (`window_activation.rs`, new; lines marked `ShareX patch: #1427` in `gpui_platform_linux.rs`, `linux.rs`, `wayland/client.rs`) | Lets a running app call `window_activation::activate(window, token)` using an `XDG_ACTIVATION_TOKEN` from another process on Wayland (validating printable ASCII up to 512 bytes, never logging the token) | Not proposed. ShareX-Rust #1427 |
| Windows opened with `focus: false` stay unfocused on X11 (`x11/window.rs`, lines marked `ShareX patch: #1338`) | Creation-time `_NET_WM_USER_TIME = 0` is now upstream in `v0.1.25` (`fast/x11_open_unfocused.rs`, `#305`). The fork still tracks `user_time_zeroed` and deletes `_NET_WM_USER_TIME` once in `X11Window::activate` (`take_user_time_zeroed`) before `_NET_ACTIVE_WINDOW` so explicit activation works on KWin | Creation-time `0` upstreamed (`#305`); activation delete not proposed yet. ShareX-Rust #1338 |
| A drop whose data comes after the next drag started (lines marked `ShareX patch: #1384` in `external_drop.rs`, `wayland/client.rs`, `x11/client.rs`) | Delivers late superseded handler drops as `ExternalDropEvent::LateDrop`, brackets late GPUI file drops around an active GPUI drag (`late_file_drop`), and preserves superseded X11 drop properties/INCR transfers (up to `XDND_MAX_SUPERSEDED = 4`) | Not proposed: builds on #436 and #254. ShareX-Rust #1384 |
| Minimum and maximum size after opening (`window_size.rs`, new; `gpui_platform_linux.rs`, `linux.rs`, `wayland/client.rs`, `wayland/window.rs`) | Adds `window_size::set_min_size` and `set_max_size` to update `xdg_toplevel` min/max logical geometry limits on open Wayland toplevel windows and commit the surface (clamping to non-negative bounds within the GPU max texture size) | Not proposed. ShareX-Rust #1705 |

### Core patches (`gpui-fast`, `sharex/gpui-fast`)

| Patch | What and why | Upstream |
|---|---|---|
| Suppress missing-font warning for GPUI Kit's sentinel font (`crates/gpui/src/text_system.rs` and `crates/gpui/src/fast/text.rs`, lines marked `ShareX patch (ShareX-Rust #1853)`) | `should_warn_missing_font` suppresses the `failed to load font` warning only for `"gpui-kit-font-that-is-not-installed"` (`SENTINEL_UNINSTALLED_FONT_FAMILY`), leaving warnings for all other missing fonts intact. Test: `sentinel_uninstalled_font_suppresses_warning_only_for_sentinel` | Not proposed: GPUI Kit sentinel-specific. ShareX-Rust #1853 |
| Draw a popup's tooltips on the popup (`crates/gpui/src/fast/beyond_window/tooltip.rs`, new, called from `set_tooltip`, `prepaint_tooltip` and `draw_roots` in `crates/gpui/src/window.rs`) | A layer opted in with `Deferred::beyond_window` is drawn on a surface of its own above the window, but the window drew every tooltip in itself, below that surface. `TooltipRequest` now keeps the popup band it was asked for in; its tooltip is placed in that popup's room and drawn in its band, above its content. Tooltips of elements in the window are unchanged. Tests: `a_tooltip_in_a_popup_is_drawn_on_the_popup`, `a_tooltip_goes_after_the_pointer_or_before_it_and_stays_in_the_room` | Not proposed yet; upstream `main` has the same code |

### Windows patches (`gpui-fast-windows`, `sharex/gpui-fast-windows`)

| Patch | What and why | Upstream |
|---|---|---|
| Track the pointer leaving a window again after its popup (`mouse_left` in `crates/gpui_platform_windows/src/fast/popup_host/mod.rs`) | The window's `WM_MOUSELEAVE` ends its leave tracking. When the pointer went to one of its popups, `mouse_left` cleared `hovered` but not `mouse_tracking`, so `start_tracking_mouse` never armed the tracking again. The next time the pointer went onto the popup the platform's `hovered` stayed set; when it went from the popup to another window, only GPUI's own flag was cleared, and coming back reported no change. GPUI sets the cursor only for a hovered window, so the other window's cursor stayed. `mouse_left` now clears `mouse_tracking` too. Test: `a_window_is_hovered_again_after_the_pointer_left_its_popup`, ignored by default because it moves the real pointer (`cargo test -p gpui_platform_windows --lib -- --ignored a_window_is_hovered_again`) | Not proposed yet |
| Stop logging absent `NonRudeHWND` property removals as errors (`crates/gpui_platform_windows/src/fast/non_rude.rs`, new, called from `WindowsWindow::new` and `set_non_rude_hwnd` in `crates/gpui_platform_windows/src/window.rs`) | `WindowsWindow::new` called `set_non_rude_hwnd(hwnd, !fullscreen)`, so every freshly created fullscreen overlay called `RemovePropW(hwnd, w!("NonRudeHWND")).log_err()` on an HWND that never had the property. `RemovePropW` returns `NULL` with `GetLastError() == ERROR_SUCCESS (0)`, which `windows-rs` turns into `Err` with `HRESULT(0)` and `.log_err()` prints as `ERROR: The operation completed successfully. (0x00000000)`. `WindowsWindow::new` now calls `set_non_rude_hwnd(hwnd, true)` only when `should_set_on_create(fullscreen)` is true, and `set_non_rude_hwnd(hwnd, false)` filters `RemovePropW` through `ignore_absent_property` so `ERROR_SUCCESS` is ignored while genuine non-zero Win32 errors are still logged. Tests: `fast::non_rude::tests` (`cargo test -p gpui_platform_windows --lib fast::non_rude::tests` on Windows) | Proposed upstream ([longbridge/gpui-fast#319](https://github.com/longbridge/gpui-fast/pull/319)); includes clearing `SetLastError(ERROR_SUCCESS)` before `RemovePropW` |

### macOS patches (`gpui-fast-macos`, `sharex/gpui-fast-macos`)

| Patch | What and why | Upstream |
|---|---|---|
| Keep popup panels at pop-up menu level (`popup_level` in `crates/gpui_platform_macos/src/fast/anchored_popup.rs`, `popup_host/mod.rs`, `NSPopUpWindowLevel` in `window.rs`) | Sets popup child panels to `max(parent_level, NSPopUpWindowLevel)` (101) after `addChildWindow:ordered:Above` (and before attachment in `anchored_popup` when `show` is false) so floating windows (level 3) do not cover dropdowns and submenus. Tests: `popup_level_keeps_menu_above_normal_and_floating_windows`, `popup_level_stays_at_higher_parent_level` | Not proposed yet. ShareX-Rust #1908 |
| Stop stale pointer replay during native file drags (`crates/gpui_platform_macos/src/fast/file_drag.rs`, `fast/mod.rs`, `window.rs`) | Cancels pending synthetic mouse replay (`invalidate_on_entry`) when an external AppKit drag enters and blocks replay while `external_files_dragged` is true (`can_replay`). Test: `native_drag_cancels_replay_even_after_exit` | Not proposed yet. ShareX-Rust #1921 |

### AT-SPI patches (`accesskit_atspi_common`, `sharex/accesskit_atspi_common`)

| Patch | What and why | Upstream |
|---|---|---|
| Expanded and has-popup states (`NodeWrapper::state` in `sharex/accesskit_atspi_common/src/node.rs`, lines marked `ShareX patch (ShareX-Rust #1226)`) | Maps AccessKit `is_expanded()` to AT-SPI `Expandable` / `Expanded` and `has_popup()` to `HasPopup`. Tests: `expanded_maps_to_expandable_and_expanded`, `a_node_without_an_expanded_state_is_not_expandable`, `has_popup_maps_to_has_popup` | Can go upstream to AccessKit as it is. ShareX-Rust #1226 |
| A combo box's value (`NodeWrapper::combo_box_value`, used in `attributes` and `notify_property_changes` in `sharex/accesskit_atspi_common/src/node.rs`) | Exposes non-empty `Role::ComboBox` value as AT-SPI `valuetext` attribute and emits `ObjectEvent::SelectionChanged` when it changes so Orca announces combo box value changes. Tests: `a_combo_box_value_is_its_valuetext`, `a_new_combo_box_value_is_a_selection_change` | Can go upstream to AccessKit. ShareX-Rust #1226 |

Drop a patch when a GPUI Fast release has it (or an equivalent); drop the whole fork once none is left.

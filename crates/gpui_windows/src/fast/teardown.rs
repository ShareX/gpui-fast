//! Window teardown after the HWND is gone.
//!
//! Closing a window from its title bar runs `DefWindowProc` → `DestroyWindow`
//! before GPUI drops the `WindowsWindow`. Upstream's `Drop` and deferred
//! teardown then call `ShowWindowAsync`, `RevokeDragDrop` and `DestroyWindow`
//! on a handle that no longer exists, and `mouse_position` calls
//! `ScreenToClient` on it, each logging `ERROR_INVALID_WINDOW_HANDLE`.
//! We record when `WM_DESTROY` arrives, revoke the drop target while the
//! handle is still valid, and skip the calls that would run on a dead handle.

use std::cell::Cell;

use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::{DRAGDROP_E_NOTREGISTERED, HWND, POINT},
    Graphics::Gdi::ScreenToClient,
    System::Ole::RevokeDragDrop,
};

/// Whether `WM_DESTROY` has been handled for a window.
#[derive(Default)]
pub(crate) struct Teardown(Cell<bool>);

impl Teardown {
    /// The HWND has been destroyed and must not be used any more.
    pub(crate) fn destroyed(&self) -> bool {
        self.0.get()
    }
}

/// Revokes the OLE drop target for `hwnd`, ignoring `DRAGDROP_E_NOTREGISTERED`
/// (`0x80040100`) when no drop target was registered or it was already revoked.
// ShareX patch (ShareX-Rust #1853)
pub(crate) fn revoke_drag_drop(hwnd: HWND) {
    let result = unsafe { RevokeDragDrop(hwnd) };
    if should_log_revoke_drag_drop_error(&result) {
        result.log_err();
    }
}

fn should_log_revoke_drag_drop_error(result: &windows::core::Result<()>) -> bool {
    matches!(result, Err(err) if err.code() != DRAGDROP_E_NOTREGISTERED)
}

/// Called from `WM_DESTROY`, while the handle is still valid.
pub(crate) fn on_destroy(teardown: &Teardown, hwnd: HWND) {
    teardown.0.set(true);
    crate::fast::popup_host::destroyed(hwnd);
    revoke_drag_drop(hwnd);
}

/// Converts `point` to client coordinates. After `WM_DESTROY` there is no
/// client area, so `point` is left in screen coordinates.
pub(crate) fn to_client(teardown: &Teardown, hwnd: HWND, point: &mut POINT) {
    if !teardown.destroyed() {
        unsafe { ScreenToClient(hwnd, point).ok().log_err() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::E_FAIL;

    #[test]
    fn revoke_drag_drop_ignores_not_registered_and_logs_other_errors() {
        assert!(!should_log_revoke_drag_drop_error(&Ok(())));
        assert!(!should_log_revoke_drag_drop_error(&Err(
            windows::core::Error::from(DRAGDROP_E_NOTREGISTERED)
        )));
        assert!(should_log_revoke_drag_drop_error(&Err(
            windows::core::Error::from(E_FAIL)
        )));
    }
}

//! ShareX patch (ShareX-Rust #1705): change a window's minimum and maximum size after it has opened.
//!
//! GPUI takes a window's minimum size only when it opens (`WindowParams::window_min_size`) and has no maximum at all;
//! on Wayland it sends `xdg_toplevel.set_max_size` once, with the GPU's texture limit. An app whose window must stay
//! within a size (a dialog that only gets wider, as Avalonia's `MaxHeight` = `MinHeight` gives) calls
//! [`set_max_size`] or [`set_min_size`] once the window is open.
//!
//! - Wayland: both limits are sent again (`xdg_toplevel.set_min_size` and `set_max_size`) and the surface is committed,
//!   so they apply without waiting for the next frame. The sizes are in the same units as GPUI's own minimum size: the
//!   window's logical pixels, as its window geometry. Only toplevels take them.
//! - X11: nothing happens. An app can set the window's `WM_NORMAL_HINTS` on its own connection.

use std::{cell::RefCell, rc::Rc};

use gpui::{Pixels, Size};

use crate::linux::external_drop::DropWindow;

/// Which limit to change, and to what: `None` for none (for the maximum, the GPU's texture limit GPUI starts with).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SizeLimit {
    Min(Option<Size<Pixels>>),
    Max(Option<Size<Pixels>>),
}

/// The `(width, height)` pairs to send as `xdg_toplevel`'s minimum and maximum size for these limits, where 0 means
/// none. The protocol makes a negative size, or a maximum under the minimum, an error that closes the connection, so
/// every size is at least 0, a maximum is at least 1 and never under the minimum (the minimum wins, as in Avalonia),
/// and both are at most `cap`, the largest surface the GPU can draw. The minimum is truncated, as GPUI truncates it,
/// and the maximum rounded up, so a window asked to stay within 1000.5 can still be 1000.5 wide.
#[cfg_attr(not(feature = "wayland"), allow(dead_code))]
pub(crate) fn protocol_limits(min: Option<Size<Pixels>>, max: Option<Size<Pixels>>, cap: i32) -> ((i32, i32), (i32, i32)) {
    let cap = cap.max(1);
    let truncated = |p: Pixels| (f32::from(p) as i32).clamp(0, cap);
    let min = min.map_or((0, 0), |s| (truncated(s.width), truncated(s.height)));
    let rounded_up = |p: Pixels, floor: i32| (f32::from(p).ceil() as i32).clamp(1, cap).max(floor);
    let max = max.map_or((cap, cap), |s| (rounded_up(s.width, min.0), rounded_up(s.height, min.1)));
    (min, max)
}

type Limiter = Rc<dyn Fn(DropWindow, SizeLimit) -> bool>;

thread_local! {
    static LIMITER: RefCell<Option<Limiter>> = const { RefCell::new(None) };
}

/// Set by the Wayland client when it connects. The X11 client sets none.
#[cfg_attr(not(feature = "wayland"), allow(dead_code))]
pub(crate) fn register(limiter: impl Fn(DropWindow, SizeLimit) -> bool + 'static) {
    LIMITER.set(Some(Rc::new(limiter)));
}

fn limit(window: DropWindow, limit: SizeLimit) -> bool {
    let limiter = LIMITER.with_borrow(|l| l.clone());
    limiter.is_some_and(|set| set(window, limit))
}

/// Gives `window` a maximum size in logical pixels, or takes it away with `None`. Call it on the main thread. Returns
/// whether the window took it: false, and nothing happens, on X11 and for a window that isn't one of the platform's
/// toplevels (a layer-shell surface, a popup).
pub fn set_max_size(window: DropWindow, size: Option<Size<Pixels>>) -> bool {
    limit(window, SizeLimit::Max(size))
}

/// Gives `window` a minimum size in logical pixels, or takes it away with `None`, as [`set_max_size`] does. A maximum
/// already set is raised to the new minimum where it is smaller.
pub fn set_min_size(window: DropWindow, size: Option<Size<Pixels>>) -> bool {
    limit(window, SizeLimit::Min(size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

    const CAP: i32 = 8192;

    #[test]
    fn no_limits_send_no_minimum_and_the_texture_cap() {
        assert_eq!(protocol_limits(None, None, CAP), ((0, 0), (CAP, CAP)));
    }

    #[test]
    fn the_input_box_keeps_its_height_and_a_width_up_to_1000() {
        let min = size(px(384.), px(120.));
        let max = size(px(1000.), px(120.));
        assert_eq!(protocol_limits(Some(min), Some(max), CAP), ((384, 120), (1000, 120)));
    }

    #[test]
    fn the_minimum_is_truncated_and_the_maximum_rounded_up() {
        let min = size(px(100.9), px(50.2));
        let max = size(px(300.1), px(200.0));
        assert_eq!(protocol_limits(Some(min), Some(max), CAP), ((100, 50), (301, 200)));
    }

    #[test]
    fn a_maximum_under_the_minimum_is_raised_to_it() {
        let min = size(px(400.), px(300.));
        let max = size(px(200.), px(500.));
        assert_eq!(protocol_limits(Some(min), Some(max), CAP), ((400, 300), (400, 500)));
    }

    #[test]
    fn sizes_stay_within_what_the_protocol_takes() {
        // Negative sizes are protocol errors; a maximum of 0 would mean none.
        let negative = size(px(-5.), px(-1.));
        assert_eq!(protocol_limits(Some(negative), Some(negative), CAP), ((0, 0), (1, 1)));
        let zero = size(px(0.), px(0.));
        assert_eq!(protocol_limits(None, Some(zero), CAP), ((0, 0), (1, 1)));
        // Nothing past the GPU's limit, the minimum included.
        let huge = size(px(1e9), px(f32::INFINITY));
        assert_eq!(protocol_limits(Some(huge), Some(huge), CAP), ((CAP, CAP), (CAP, CAP)));
        // NaN casts to 0.
        let nan = size(px(f32::NAN), px(f32::NAN));
        assert_eq!(protocol_limits(Some(nan), Some(nan), CAP), ((0, 0), (1, 1)));
        // A cap the renderer reports as 0 still gives a valid maximum.
        assert_eq!(protocol_limits(None, None, 0), ((0, 0), (1, 1)));
    }

    #[test]
    fn limits_reach_the_registered_limiter_and_its_answer_comes_back() {
        let window = DropWindow::Wayland(7);
        LIMITER.set(None);
        assert!(!set_max_size(window, None));

        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        register(move |w, l| {
            s.borrow_mut().push((w, l));
            !matches!(w, DropWindow::X11(_))
        });
        let max = size(px(1000.), px(120.));
        assert!(set_max_size(window, Some(max)));
        assert!(set_min_size(window, None));
        assert!(!set_max_size(DropWindow::X11(3), None));
        assert_eq!(
            seen.borrow().as_slice(),
            [
                (window, SizeLimit::Max(Some(max))),
                (window, SizeLimit::Min(None)),
                (DropWindow::X11(3), SizeLimit::Max(None)),
            ]
        );
        LIMITER.set(None);
    }
}

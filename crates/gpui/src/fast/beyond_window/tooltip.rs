//! The tooltip of an element in a popup shown beyond the window.
//!
//! A window draws its tooltip last, in itself, which would be below the
//! popup's surface. A tooltip asked for while a popup prepainted is drawn in
//! that popup's band instead: on its surface, above what it draws, and placed
//! in its room, since the pointer may be past the window's edge there.

use crate::{
    AnyElement, AnyTooltip, App, Bounds, ContentMask, Pixels, TooltipId, Window, point, px,
    window::TooltipRequest,
};

use super::{DeferredBeyond, Scope, bands};

/// How far from the pointer a tooltip is placed, as in the window.
const GAP: Pixels = px(1.);

/// Forwarded to by [`Window::set_tooltip`]: the request notes the popup the
/// element asking for `tooltip` is prepainted in.
pub(crate) fn request(window: &mut Window, id: TooltipId, tooltip: AnyTooltip) {
    let fast_band = bands::prepaint_band(window);
    window
        .next_frame
        .tooltip_requests
        .push(Some(TooltipRequest {
            id,
            tooltip,
            fast_band,
        }));
}

/// The tooltip `request`, of an element in a popup, is placed again, by the
/// popup's room instead of the window, and is drawn in that popup. The
/// window's own tooltips stay where they are.
pub(crate) fn place(window: &mut Window, request: &TooltipRequest, tooltip: &mut Bounds<Pixels>) {
    let band = request.fast_band;
    let scope = window.fast_popups.popup(band).map(|popup| Scope {
        band,
        room: popup.room,
    });
    window.fast_popups.tooltip = scope;
    let Some(Scope { room, .. }) = scope else {
        return;
    };
    let mouse = request.tooltip.mouse_position;
    tooltip.origin = point(
        place_along(mouse.x, tooltip.size.width, room.left(), room.right()),
        place_along(mouse.y, tooltip.size.height, room.top(), room.bottom()),
    );
}

/// After the pointer, or before it when it does not fit there; when it fits
/// on neither side, as far after it as there is room, from `start` on.
fn place_along(mouse: Pixels, extent: Pixels, start: Pixels, end: Pixels) -> Pixels {
    let after = mouse + GAP;
    let before = mouse - extent - GAP;
    if after + extent <= end {
        after
    } else if before >= start {
        before
    } else {
        (end - extent).max(start)
    }
}

/// Prepaints `element`, the tooltip placed last, where [`place`] put it.
pub(crate) fn prepaint(element: &mut AnyElement, window: &mut Window, cx: &mut App) {
    let Some(Scope { band, room }) = window.fast_popups.tooltip else {
        element.prepaint(window, cx);
        return;
    };
    let previous = bands::switch_prepaint_to(window, band);
    window.content_mask_stack.push(ContentMask { bounds: room });
    element.prepaint(window, cx);
    window.content_mask_stack.pop();
    bands::switch_prepaint_to(window, previous);
}

/// Paints `element`, the tooltip shown, where [`place`] put it.
pub(crate) fn paint(element: &mut AnyElement, window: &mut Window, cx: &mut App) {
    let scope = window.fast_popups.tooltip;
    super::begin_paint(
        window,
        DeferredBeyond {
            scope,
            ..Default::default()
        },
    );
    element.paint(window, cx);
    super::finish_deferred(window);
}

#[cfg(test)]
mod tests {
    use super::place_along;
    use crate::px;

    #[test]
    fn a_tooltip_goes_after_the_pointer_or_before_it_and_stays_in_the_room() {
        let place = |mouse, extent| place_along(px(mouse), px(extent), px(-500.), px(-100.));
        assert_eq!(place(-400., 50.), px(-399.));
        assert_eq!(place(-120., 50.), px(-171.));
        assert_eq!(place(-300., 300.), px(-400.));
        assert_eq!(place(-300., 600.), px(-500.));
    }
}

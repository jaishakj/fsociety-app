//! Finger-tracked product gallery pager math: 1:1 drag, rubber-band at both
//! ends (no modulo wrap teleport), and velocity-aware page settle.

pub const RUBBER_BAND_CONSTANT: f32 = 0.55;
pub const PAGER_FLING_VELOCITY_PX_S: f32 = 380.0;

/// iOS-style rubber-band overscroll formula:
/// `stretch = (1 - 1 / (d * 0.55 / dim + 1)) * dim / 0.55`.
pub fn rubber_band_offset(overscroll: f32, dim: f32) -> f32 {
    if dim <= 1.0 || overscroll == 0.0 {
        return 0.0;
    }
    let d = overscroll.abs();
    let mag = (1.0 - 1.0 / (d * RUBBER_BAND_CONSTANT / dim + 1.0)) * dim / RUBBER_BAND_CONSTANT;
    mag.copysign(overscroll)
}

/// Apply edge resistance when dragging past page `0` or `page_count - 1`.
pub fn constrained_drag_offset(
    raw_delta_x: f32,
    current_index: usize,
    page_count: usize,
    dim: f32,
) -> f32 {
    if page_count <= 1 {
        return rubber_band_offset(raw_delta_x, dim);
    }
    let at_start_pulling_right = current_index == 0 && raw_delta_x > 0.0;
    let at_end_pulling_left = current_index + 1 >= page_count && raw_delta_x < 0.0;
    if at_start_pulling_right || at_end_pulling_left {
        rubber_band_offset(raw_delta_x, dim)
    } else {
        raw_delta_x
    }
}

/// Choose the settled gallery page after finger lift. Never wraps modulo.
pub fn settle_target_page(
    current_index: usize,
    page_count: usize,
    drag_delta_x: f32,
    velocity_x_px_s: f32,
    dim: f32,
) -> usize {
    if page_count <= 1 {
        return 0;
    }
    let threshold = (dim * 0.25).max(40.0);
    let step: isize = if velocity_x_px_s <= -PAGER_FLING_VELOCITY_PX_S || drag_delta_x <= -threshold
    {
        1
    } else if velocity_x_px_s >= PAGER_FLING_VELOCITY_PX_S || drag_delta_x >= threshold {
        -1
    } else {
        0
    };
    let next = current_index as isize + step;
    next.clamp(0, page_count as isize - 1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rubber_band_is_zero_at_rest_and_sublinear() {
        assert_eq!(rubber_band_offset(0.0, 360.0), 0.0);
        let small = rubber_band_offset(40.0, 360.0);
        let big = rubber_band_offset(400.0, 360.0);
        assert!(small > 0.0 && small < 40.0);
        assert!(big > small && big < 400.0);
        assert!((rubber_band_offset(-40.0, 360.0) + small).abs() < 1e-5);
    }

    #[test]
    fn settle_target_clamps_without_wrapping() {
        assert_eq!(settle_target_page(0, 4, 180.0, 600.0, 360.0), 0);
        assert_eq!(settle_target_page(3, 4, -180.0, -600.0, 360.0), 3);
        assert_eq!(settle_target_page(1, 4, -120.0, 0.0, 360.0), 2);
        assert_eq!(settle_target_page(2, 4, 120.0, 0.0, 360.0), 1);
        assert_eq!(settle_target_page(1, 4, -10.0, -450.0, 360.0), 2);
        assert_eq!(settle_target_page(1, 4, -20.0, 0.0, 360.0), 1);
    }
}

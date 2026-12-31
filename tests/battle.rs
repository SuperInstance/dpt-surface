use dpt_surface::{surface_depth, transducer_depth, SurfaceError};

/// Integers a local lifter emits for `$SDDPT,1.50,*4D`: `depth_mm` 1500 and
/// no `dpt_offset_mm`. This crate consumes those integers. It does not parse
/// the sentence.
#[test]
fn missing_offset_refuses_surface_and_keeps_transducer_depth() {
    let depth_mm = 1500;
    let offset_mm: Option<i64> = None;
    assert_eq!(
        surface_depth(depth_mm, offset_mm),
        Err(SurfaceError::MissingOffset)
    );
    assert_eq!(transducer_depth(depth_mm), 1500);
}

/// Integers a local lifter emits for `$SDDPT,1.50,0.5*66`: `depth_mm` 1500
/// and `dpt_offset_mm` 500.
#[test]
fn present_offset_500_returns_surface_2000() {
    assert_eq!(surface_depth(1500, Some(500)), Ok(2000));
    assert_eq!(transducer_depth(1500), 1500);
}

#[test]
fn negative_offset_returns_checked_surface_depth() {
    assert_eq!(surface_depth(8000, Some(-1200)), Ok(6800));
    assert_eq!(transducer_depth(8000), 8000);
}

#[test]
fn present_zero_offset_is_surface_equal_to_transducer() {
    assert_eq!(surface_depth(1500, Some(0)), Ok(1500));
}

#[test]
fn missing_offset_is_not_treated_as_zero() {
    assert_eq!(
        surface_depth(1500, None),
        Err(SurfaceError::MissingOffset)
    );
    assert_eq!(surface_depth(1500, Some(0)), Ok(1500));
}

#[test]
fn overflow_is_a_refusal() {
    assert_eq!(
        surface_depth(i64::MAX, Some(1)),
        Err(SurfaceError::Overflow)
    );
    assert_eq!(transducer_depth(i64::MAX), i64::MAX);
}

#[test]
fn underflow_is_an_overflow_refusal() {
    assert_eq!(
        surface_depth(i64::MIN, Some(-1)),
        Err(SurfaceError::Overflow)
    );
    assert_eq!(transducer_depth(i64::MIN), i64::MIN);
}

#[test]
fn overflow_and_missing_offset_are_separate_errors() {
    assert_eq!(
        surface_depth(1500, None),
        Err(SurfaceError::MissingOffset)
    );
    assert_eq!(
        surface_depth(i64::MAX, Some(1)),
        Err(SurfaceError::Overflow)
    );
}

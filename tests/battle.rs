use dpt_surface::{keel_clearance, surface_depth, transducer_depth, SurfaceError};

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

/// A negative DPT offset is measured from the transducer to the keel, so the
/// sum is water under the keel. Calling it surface depth would be wrong.
#[test]
fn negative_offset_is_keel_clearance_and_not_surface_depth() {
    assert_eq!(
        surface_depth(8000, Some(-1200)),
        Err(SurfaceError::KeelOffset)
    );
    assert_eq!(keel_clearance(8000, Some(-1200)), Ok(6800));
    assert_eq!(transducer_depth(8000), 8000);
}

/// The two calls never both answer for the same sentence, except at zero,
/// where the transducer depth is the answer to both.
#[test]
fn one_offset_answers_one_question() {
    for offset in [-5000, -1, 1, 500] {
        let surface = surface_depth(8000, Some(offset));
        let keel = keel_clearance(8000, Some(offset));
        assert!(surface.is_ok() != keel.is_ok(), "offset {offset}");
    }
    assert_eq!(surface_depth(8000, Some(0)), keel_clearance(8000, Some(0)));
    assert_eq!(
        keel_clearance(1500, Some(500)),
        Err(SurfaceError::WaterlineOffset)
    );
    assert_eq!(keel_clearance(1500, None), Err(SurfaceError::MissingOffset));
}

#[test]
fn present_zero_offset_is_surface_equal_to_transducer() {
    assert_eq!(surface_depth(1500, Some(0)), Ok(1500));
}

#[test]
fn missing_offset_is_not_treated_as_zero() {
    assert_eq!(surface_depth(1500, None), Err(SurfaceError::MissingOffset));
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
        keel_clearance(i64::MIN, Some(-1)),
        Err(SurfaceError::Overflow)
    );
    assert_eq!(transducer_depth(i64::MIN), i64::MIN);
}

#[test]
fn overflow_and_missing_offset_are_separate_errors() {
    assert_eq!(surface_depth(1500, None), Err(SurfaceError::MissingOffset));
    assert_eq!(
        surface_depth(i64::MAX, Some(1)),
        Err(SurfaceError::Overflow)
    );
}

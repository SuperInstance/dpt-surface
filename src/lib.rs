//! Checked surface depth or keel clearance from transducer `depth_mm` and
//! optional `dpt_offset_mm`.
//!
//! In NMEA 0183 the sign of the DPT offset says what it is measured to. A
//! positive offset reaches the waterline, so the sum is surface depth. A
//! negative offset reaches the keel, so the sum is water under the keel.
//!
//! The caller lifts first. This crate consumes integers. It does not parse NMEA.
//! A missing offset is a refusal. Overflow is a separate refusal.
//! Transducer depth stays available when surface depth is refused.
//!
//! ```
//! use dpt_surface::{keel_clearance, surface_depth, transducer_depth, SurfaceError};
//!
//! let depth_mm = 1500;
//! assert_eq!(transducer_depth(depth_mm), 1500);
//! assert_eq!(surface_depth(depth_mm, Some(500)), Ok(2000));
//! assert_eq!(surface_depth(depth_mm, None), Err(SurfaceError::MissingOffset));
//!
//! assert_eq!(surface_depth(8000, Some(-1200)), Err(SurfaceError::KeelOffset));
//! assert_eq!(keel_clearance(8000, Some(-1200)), Ok(6800));
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Why surface depth or keel clearance was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceError {
    /// The offset was absent. The crate does not invent zero.
    MissingOffset,
    /// `depth_mm + offset_mm` does not fit in `i64`.
    Overflow,
    /// Surface depth was asked for, but the offset is negative: it is measured
    /// to the keel. Use [`keel_clearance`].
    KeelOffset,
    /// Keel clearance was asked for, but the offset is positive: it is measured
    /// to the waterline. Use [`surface_depth`].
    WaterlineOffset,
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurfaceError::MissingOffset => write!(f, "missing dpt offset"),
            SurfaceError::Overflow => write!(f, "surface depth overflow"),
            SurfaceError::KeelOffset => write!(f, "dpt offset is measured to the keel"),
            SurfaceError::WaterlineOffset => {
                write!(f, "dpt offset is measured to the waterline")
            }
        }
    }
}

impl std::error::Error for SurfaceError {}

/// Return transducer depth unchanged.
///
/// Call this even when [`surface_depth`] refuses. `depth_mm` is transducer
/// depth. It is not surface depth.
pub fn transducer_depth(depth_mm: i64) -> i64 {
    depth_mm
}

/// Return surface depth as a checked integer.
///
/// Surface depth is `depth_mm + offset_mm` when the offset is zero or positive.
/// A negative offset is [`SurfaceError::KeelOffset`]: it is measured to the
/// keel, so the sum would not be a surface depth.
///
/// `None` is [`SurfaceError::MissingOffset`]. The crate does not treat a
/// missing offset as zero. A present offset of `0` is a real zero and
/// returns `depth_mm`.
///
/// The add is checked. Overflow is [`SurfaceError::Overflow`].
pub fn surface_depth(depth_mm: i64, offset_mm: Option<i64>) -> Result<i64, SurfaceError> {
    let Some(offset_mm) = offset_mm else {
        return Err(SurfaceError::MissingOffset);
    };
    if offset_mm < 0 {
        return Err(SurfaceError::KeelOffset);
    }
    depth_mm
        .checked_add(offset_mm)
        .ok_or(SurfaceError::Overflow)
}

/// Return the water under the keel as a checked integer.
///
/// Keel clearance is `depth_mm + offset_mm` when the offset is zero or
/// negative. A positive offset is [`SurfaceError::WaterlineOffset`]. `None` is
/// [`SurfaceError::MissingOffset`]. An offset of `0` puts the transducer at the
/// keel, or says nothing about where it is: the sentence cannot tell you which.
///
/// The result can be negative when the keel is below the reported bottom.
pub fn keel_clearance(depth_mm: i64, offset_mm: Option<i64>) -> Result<i64, SurfaceError> {
    let Some(offset_mm) = offset_mm else {
        return Err(SurfaceError::MissingOffset);
    };
    if offset_mm > 0 {
        return Err(SurfaceError::WaterlineOffset);
    }
    depth_mm
        .checked_add(offset_mm)
        .ok_or(SurfaceError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_offset_is_refused() {
        assert_eq!(surface_depth(1500, None), Err(SurfaceError::MissingOffset));
    }

    #[test]
    fn missing_offset_keeps_transducer_depth() {
        let depth_mm = 1500;
        assert_eq!(
            surface_depth(depth_mm, None),
            Err(SurfaceError::MissingOffset)
        );
        assert_eq!(transducer_depth(depth_mm), 1500);
    }

    #[test]
    fn positive_offset_adds() {
        assert_eq!(surface_depth(1500, Some(500)), Ok(2000));
    }

    #[test]
    fn negative_offset_is_measured_to_the_keel() {
        assert_eq!(
            surface_depth(8000, Some(-1200)),
            Err(SurfaceError::KeelOffset)
        );
        assert_eq!(keel_clearance(8000, Some(-1200)), Ok(6800));
        assert_eq!(keel_clearance(1000, Some(-1200)), Ok(-200));
    }

    #[test]
    fn present_zero_offset_is_not_missing() {
        assert_eq!(surface_depth(1500, Some(0)), Ok(1500));
        assert_ne!(surface_depth(1500, None), surface_depth(1500, Some(0)));
    }

    #[test]
    fn overflow_is_refused() {
        assert_eq!(
            surface_depth(i64::MAX, Some(1)),
            Err(SurfaceError::Overflow)
        );
    }

    #[test]
    fn underflow_is_refused() {
        assert_eq!(
            keel_clearance(i64::MIN, Some(-1)),
            Err(SurfaceError::Overflow)
        );
    }

    #[test]
    fn overflow_keeps_transducer_depth() {
        assert_eq!(
            surface_depth(i64::MAX, Some(1)),
            Err(SurfaceError::Overflow)
        );
        assert_eq!(transducer_depth(i64::MAX), i64::MAX);
    }

    #[test]
    fn transducer_depth_is_identity() {
        assert_eq!(transducer_depth(1500), 1500);
        assert_eq!(transducer_depth(-40), -40);
    }

    #[test]
    fn missing_offset_and_overflow_are_distinct() {
        assert_ne!(SurfaceError::MissingOffset, SurfaceError::Overflow);
        assert_eq!(
            SurfaceError::MissingOffset.to_string(),
            "missing dpt offset"
        );
        assert_eq!(SurfaceError::Overflow.to_string(), "surface depth overflow");
    }
}

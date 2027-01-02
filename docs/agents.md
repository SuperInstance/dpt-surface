# dpt-surface agent contract

## Call

- `surface_depth(depth_mm: i64, offset_mm: Option<i64>) -> Result<i64, SurfaceError>`
- `keel_clearance(depth_mm: i64, offset_mm: Option<i64>) -> Result<i64, SurfaceError>`
- `transducer_depth(depth_mm: i64) -> i64`
- `SurfaceError::MissingOffset`
- `SurfaceError::Overflow`
- `SurfaceError::KeelOffset`
- `SurfaceError::WaterlineOffset`

The caller lifts first. Pass the lifted integers. Do not parse NMEA here. Do not call a lifter from this crate.

`offset_mm` is `Some` only when the offset fact exists. Pass `None` when that fact is absent.

## Success

`Ok(surface_mm)` is the checked sum `depth_mm + offset_mm`. Both integers were present, the offset was zero or positive, and the sum fit in `i64`. `keel_clearance` is the same sum for a zero or negative offset.

`transducer_depth(depth_mm)` returns `depth_mm`. Call it on success and on refusal.

## Failure

| Error | Meaning |
|---|---|
| `SurfaceError::MissingOffset` | `offset_mm` was `None`. Surface depth is refused. Zero is not invented. |
| `SurfaceError::Overflow` | `depth_mm + offset_mm` does not fit in `i64`. Surface depth is refused. The sum is not wrapped. |
| `SurfaceError::KeelOffset` | The offset is negative, so it is measured to the keel. Call `keel_clearance`. |
| `SurfaceError::WaterlineOffset` | The offset is positive, so it is measured to the waterline. Call `surface_depth`. |

On any error, return no surface depth. Keep `depth_mm` through `transducer_depth`. Do not retry a missing offset as `Some(0)`.

## Invariants

- `depth_mm` is transducer depth. It is not surface depth.
- A missing offset is not zero.
- A present offset of `0` is a real zero. `surface_depth(depth_mm, Some(0))` returns `Ok(depth_mm)`.
- A negative offset is measured to the keel. It never gives a surface depth. The add stays checked.
- Every refusal has its own error.
- Transducer depth stays available when surface depth is refused.
- Integers stay integers. Do not round-trip them through floating point before a later equality check.
- This arithmetic does not belong inside the lifter.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, unit conversion, query answering, inventing a missing offset, wrapping overflow, and treating `depth_mm` as surface depth.

## does-not-prove

`Ok(surface_mm)` does not prove that the sounder is correct, that the talker is the device you meant, or that a later display used millimetres.

A successful add does not prove that `depth_mm` was already surface depth.

A successful add does not prove that a missing offset was zero. A missing offset is a refusal.

Published `nmea-lift` 0.1.3 emits `dpt_offset_mm` when the offset field is present. A lift from a different build that emits `dpt_offset_mm` does not prove that the published integer was produced.

This crate does not prove that surface-depth arithmetic belongs inside the lifter. The caller lifts first. This crate consumes the integers.

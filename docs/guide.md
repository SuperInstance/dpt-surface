# dpt-surface guide

## Why surface depth is a separate job

A DPT sentence reports transducer depth. Surface depth is transducer depth plus a DPT offset measured to the waterline, which is a positive number. A negative offset is measured to the keel, and the sum is then water under the keel. A lifter that keeps those two millimetre facts separate leaves the sum to the caller. Nearby parsers either drop the offset or store `0.0` when the offset field is empty.

`dpt-surface` is the caller add. It takes integers. It does not parse NMEA. The caller lifts first.

Published `nmea-lift` 0.1.3 on `$SDDPT,1.50,*4D` emits `depth_mm` `1500` and no `dpt_offset_mm`. On `$SDDPT,1.50,0.5*66` it emits `depth_mm` `1500` and `dpt_offset_mm` `500`. This crate consumes those integers. Published `nmea-lift` 0.1.3 emits `dpt_offset_mm` when the DPT offset field is present. An empty offset still emits no offset fact. The caller still lifts first and passes the integers.

## The three calls

`transducer_depth(depth_mm)` returns `depth_mm`. That value stays available when surface depth is refused.

`surface_depth(depth_mm, offset_mm)` needs both integers:

```text
surface_mm = depth_mm + dpt_offset_mm
```

That holds for a zero or positive offset. `keel_clearance(depth_mm, offset_mm)` is the same sum for a zero or negative one. Each refuses the other sign.

The add is `i64::checked_add`. A result outside `i64` is a refusal.

## Missing offset

`offset_mm` is `Option<i64>`. `None` means the offset fact was absent. The crate returns `Err(SurfaceError::MissingOffset)`. It does not invent `0`.

A present offset of `0` is different. `Some(0)` is a real zero. Surface depth then equals transducer depth, and the call succeeds.

| Offset argument | Meaning | Surface depth |
|---|---|---|
| `None` | offset fact absent | refused: missing offset |
| `Some(0)` | offset fact present and zero | `Ok(depth_mm)` |
| `Some(500)` | offset fact present | `Ok(depth_mm + 500)` |
| `Some(-1200)` | measured to the keel | refused: `KeelOffset`; `keel_clearance` gives `Ok(depth_mm - 1200)` |

Keep `depth_mm` after a missing-offset refusal. The transducer reading is still a transducer reading.

## Overflow

`i64::MAX + 1` does not fit. `i64::MIN + -1` does not fit in `keel_clearance`. Both return `Err(SurfaceError::Overflow)`. The crate does not wrap. Overflow is not a missing offset.

Keep `depth_mm` after an overflow refusal.

## Worked missing offset

Published `nmea-lift` 0.1.3 lift of `$SDDPT,1.50,*4D` yields `depth_mm = 1500` and no offset fact.

```rust
use dpt_surface::{surface_depth, transducer_depth, SurfaceError};

assert_eq!(transducer_depth(1500), 1500);
assert_eq!(
    surface_depth(1500, None),
    Err(SurfaceError::MissingOffset)
);
```

A later query or display that needs surface depth must wait for an offset fact. Filling `0` would invent a measurement the sentence did not carry.

## Worked present offset

Published `nmea-lift` 0.1.3 lift of `$SDDPT,1.50,0.5*66` yields `depth_mm = 1500` and `dpt_offset_mm = 500`.

```rust
use dpt_surface::surface_depth;

assert_eq!(surface_depth(1500, Some(500)), Ok(2000));
```

## Composing with a lifter

1. Lift the sentence.
2. Read `depth_mm`.
3. Read `dpt_offset_mm` only if that fact exists.
4. Call `surface_depth`.
5. On success, keep transducer depth and surface depth as separate integers.

The lifter stays a lifter. This arithmetic does not belong inside the lifter.

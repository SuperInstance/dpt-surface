# dpt-surface

[Source](https://github.com/SuperInstance/dpt-surface) · [API docs](https://docs.rs/dpt-surface) · [crates.io](https://crates.io/crates/dpt-surface)

`dpt-surface` returns surface depth or keel clearance from transducer `depth_mm` and optional signed `dpt_offset_mm`. In NMEA 0183 a positive offset is measured to the waterline and a negative one to the keel, so each sign answers a different question. The result is a checked integer. If the offset is absent, both are refused. The crate does not invent zero. Transducer depth stays available when surface depth is refused.

This crate does not parse NMEA. The caller lifts first, then passes the integers. Published `nmea-lift` 0.1.3 on `$SDDPT,1.50,*4D` emits `depth_mm` `1500` and no `dpt_offset_mm`. On `$SDDPT,1.50,0.5*66` it emits `dpt_offset_mm` `500`. This crate consumes those integers.

This is an independent crate. It has no dependencies.

## Install

```sh
cargo add dpt-surface
```

The library name is `dpt_surface`. The crate is independent.

```rust
use dpt_surface::{surface_depth, transducer_depth, SurfaceError};

let depth_mm = 1500;
let offset_mm = Some(500);
let transducer = transducer_depth(depth_mm);
match surface_depth(depth_mm, offset_mm) {
    Ok(surface_mm) => println!("transducer {transducer} surface {surface_mm}"),
    Err(SurfaceError::MissingOffset) => {
        println!("transducer {transducer}; surface refused: missing offset")
    }
    Err(SurfaceError::Overflow) => {
        println!("transducer {transducer}; surface refused: overflow")
    }
    Err(reason) => println!("transducer {transducer}; surface refused: {reason}"),
}
```

## Level 1 — add a present offset

`surface_depth(depth_mm, offset_mm)` returns `Ok(depth_mm + offset_mm)` when the offset is zero or positive and the checked add fits in `i64`. Depth `1500` and offset `500` return `2000`. A negative offset is refused, because it is measured to the keel. `keel_clearance(8000, Some(-1200))` returns `Ok(6800)`: 6.8 m of water under the keel. A present offset of `0` is a real zero and returns the transducer depth.

`transducer_depth(depth_mm)` returns `depth_mm` unchanged. `depth_mm` is transducer depth.

## Level 2 — missing offset and overflow

| Call | Result |
|---|---|
| `surface_depth(1500, Some(500))` | `Ok(2000)` |
| `surface_depth(8000, Some(-1200))` | `Err(SurfaceError::KeelOffset)` |
| `keel_clearance(8000, Some(-1200))` | `Ok(6800)` |
| `keel_clearance(1500, Some(500))` | `Err(SurfaceError::WaterlineOffset)` |
| `surface_depth(1500, Some(0))` | `Ok(1500)` |
| `surface_depth(1500, None)` | `Err(SurfaceError::MissingOffset)` |
| `surface_depth(i64::MAX, Some(1))` | `Err(SurfaceError::Overflow)` |
| `keel_clearance(i64::MIN, Some(-1))` | `Err(SurfaceError::Overflow)` |

`MissingOffset` and `Overflow` are separate errors. A missing offset is not overflow, and overflow is not a missing offset. On either refusal, `transducer_depth` still returns the original `depth_mm`.

Do not replace `None` with `Some(0)`. A missing offset is not zero.

## Level 3 — lift first, then add

1. Lift the DPT sentence with the caller's lifter.
2. Keep `depth_mm` as transducer depth.
3. Pass `Some(dpt_offset_mm)` only when that fact was emitted.
4. Pass `None` when the offset fact is absent.
5. Use surface depth only on `Ok`. Keep transducer depth on `Err`.

This crate does not call a lifter. Surface-depth arithmetic stays outside the lifter.

## Level 4 — what a successful surface depth does not prove

`Ok(surface_mm)` shows that an offset integer was present and that the checked add fit in `i64`. It does not show that the sounder is correct, that `depth_mm` was already surface depth, or that a missing offset was zero. Published `nmea-lift` 0.1.3 emits `dpt_offset_mm` when the DPT offset field is present. An empty offset still emits no `dpt_offset_mm` fact.

The tests refuse a missing offset, refuse a negative offset as surface depth, refuse overflow, keep a present zero distinct from a missing offset, and keep transducer depth when surface depth is refused.

## Changed in 0.2.0

Before 0.2.0, `surface_depth` accepted a negative offset and returned water under the keel under the name surface depth. It now returns `KeelOffset`. Call `keel_clearance` for that number. `SurfaceError` has two new variants, so an exhaustive `match` needs updating.

## For agents

1. Call `surface_depth` with the lifted integers. Do not parse NMEA in this crate.
2. On `MissingOffset`, keep `depth_mm` as transducer depth. Do not invent zero.
3. On `Overflow`, keep `depth_mm`. Do not wrap the sum.
4. Do not treat `depth_mm` as surface depth. On `KeelOffset`, call `keel_clearance`, and do not show that number as surface depth.
5. Read [docs/guide.md](docs/guide.md) for the add and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`nmea-lift`](https://crates.io/crates/nmea-lift): lifts `depth_mm` and `dpt_offset_mm` from DPT
- [`nmea-quantity`](https://crates.io/crates/nmea-quantity): gives a lifted integer its scale and unit
- [`hdg-true`](https://crates.io/crates/hdg-true): the same kind of checked sum, for heading

## License

MIT OR Apache-2.0.

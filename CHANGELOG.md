# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-02

### Changed

- **Breaking:** The crate is now licensed under `MIT OR Apache-2.0` instead of
  `EUPL-1.2`.
- **Breaking:** Removed the inherent float methods that only forwarded to the inner
  value and returned a plain float or `bool` (for example `sin`, `ln`, `powf`,
  `recip`, `is_nan`, `is_sign_positive`). Method calls such as `value.sin()` still
  work through `Deref`; path-style calls such as `.map(UnitInterval::sin)` no
  longer compile. Methods that return an interval type (`abs`, `sqrt`, `floor`,
  signed `sin`/`cos`, ...) remain.
- **Breaking:** `UnitInterval` stores zero as `+0.0`. Every safe constructor
  normalizes `-0.0`, and the `bytemuck` `CheckedBitPattern` implementation
  rejects the `-0.0` bit pattern.
- The `num-traits` `Pow` implementations use a `u64` exponent internally, so large
  `u32` exponents are no longer truncated on 16-bit targets.

### Fixed

- `lerp` returns exactly `start` at `0` and exactly `end` at `1` for all finite
  inputs, and exactly `start` when `start == end`. Before, rounding could miss the
  end points, and an overflowing `end - start` produced `NaN`.
- `UnitInterval::ONE.saturating_div` of a value created from `-0.0` returned `0`
  instead of `1`.

### Added

- Property tests (proptest), Kani proof harnesses for the `f32` invariants, and a
  cargo-mutants configuration. `task test:prop`, `task kani` and `task mutants` run
  them with CPU and memory limits.
- CI jobs for a fuzz smoke test and the Kani proofs. The default-features test job
  now tests the default feature set.

## [0.1.0] - 2026-04-23

- Initial release.

[0.2.0]: https://github.com/sunsided/unit-intervals/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/sunsided/unit-intervals/releases/tag/v0.1.0

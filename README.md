# pwo-ink-geometry

Rust geometry for selecting and editing vector strokes. Progressive Web Office
uses the distance from a pointer to a closed line segment to pick lines in its
drawing and painting editors and to insert bends. A native ink editor can use
the same function. The caller supplies the selection tolerance in drawing units.

## Native Rust API

For adjacent checkouts, add the following dependency to the consumer's manifest.

```toml
[dependencies]
pwo-ink-geometry = { path = "../pwo-ink-geometry" }
```

For reproducible builds from Git, use the repository URL and pin a full commit
with Cargo's `rev` dependency field.

```rust
use pwo_ink_geometry::segment_distance;

let distance = segment_distance([3.0, 4.0], [1.0, 1.0], [1.0, 5.0]);
assert_eq!(distance, 2.0);
```

Pass finite coordinates in a common unit. A zero-length segment is a single
point. The squared segment length and dot product must be representable in
double precision.

## WebAssembly

A Rust application targeting WebAssembly can use the default crate. The
optional `web-abi` feature builds a standalone module for JavaScript, exports
`distance(px, py, x1, y1, x2, y2) -> f64` and imports `Math.hypot` from the
host. PWO embeds the built module and owns its browser fallback.

Run these commands from the repository root to test the native API and the
browser ABI with the same compiler used by PWO.

```sh
rustup toolchain install 1.98.1 --profile minimal --target wasm32-unknown-unknown
cargo +1.98.1 test --locked --offline
cargo +1.98.1 build --locked --offline --release --features web-abi --target wasm32-unknown-unknown
node --test tests/web-abi.mjs
```

## Provenance and license

The Rust port derives from two Progressive Web Office functions introduced
by Git author `s-celles-bot`. The PWO package identifies Sébastien Celles
as its author. The file copyright notice is **2026 Progressive Web Office
contributors**. [Painting source](https://github.com/progressive-web-office/progressive-web-office.github.io/blob/db8231a3d9593dc8f57a0418fb18ed8ba03c7b8a/src/paint/vector.ts#L45)
and [drawing source](https://github.com/progressive-web-office/progressive-web-office.github.io/blob/391240a4c846e2092859ec43e6d3ddaa011a928b/src/draw/editor.ts#L824).

The crate is licensed under AGPL-3.0-or-later and has no Cargo dependencies.
Keep the notices and license when redistributing it. The source and build
commands above accompany its WebAssembly form. [License](LICENSE.md)

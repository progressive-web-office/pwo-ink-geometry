import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import test from 'node:test';

test('DRAW-014, DRAW-017, DRAW-018 select segments through the browser ABI', async () => {
  const wasm = join(process.env.CARGO_TARGET_DIR ?? 'target',
    'wasm32-unknown-unknown/release/pwo_ink_geometry.wasm');
  const { instance } = await WebAssembly.instantiate(await readFile(wasm), { Math });
  const { distance } = instance.exports;
  assert.equal(distance(-1, 7, 0, 0, 6, 8), 5); // Within the projected segment.
  assert.equal(distance(9, 12, 0, 0, 6, 8), 5); // Beyond the endpoint.
  assert.equal(distance(0, 0, -3, -4, -3, -4), 5); // Zero-length stroke.
});

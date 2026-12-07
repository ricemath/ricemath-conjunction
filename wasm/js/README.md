# @ricemath/conjunction

JavaScript wrapper of the ricemath conjunction WebAssembly module: closest approach, encounter frame
and plane, and probability of collision (Pc) in f64 and f32. The package holds the module
(`conjunction.wasm`); the wrapper computes nothing itself. It needs Node 22 or later, or a browser.

## Install

```sh
npm install @ricemath/conjunction
```

## Example (Node)

```js
import { load, ConjunctionError } from '@ricemath/conjunction';

// With no argument, load() reads the conjunction.wasm file of the package.
const m = await load();
console.log(m.version);
console.log(m.f64.normalInterval(-1, 1));
try {
  m.f64.normalInterval(NaN, NaN);
} catch (e) {
  if (e instanceof ConjunctionError) console.log(e.code, e.input);
}
```

`load(bytes)` also accepts module bytes or a compiled `WebAssembly.Module`. In a browser, `load()` fetches
`conjunction.wasm` next to `conjunction.js`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-conjunction-rust/blob/HEAD/docs/wasm.md) for the
functions, arguments, records, errors and rules.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

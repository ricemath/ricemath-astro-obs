# @ricemath/astro-obs

JavaScript wrapper of the astro-obs WebAssembly module (observational astronomy: airmass,
refraction, extinction, photometry, plate scale, signal to noise). The package holds the module
file `astro-obs.wasm`; the wrapper computes nothing, every number comes from the module.
ES module for Node 22 or later and browsers.

## Install

```sh
npm install @ricemath/astro-obs
```

## Example (Node)

```js
import { load, AstroObsError } from "@ricemath/astro-obs";

// With no argument, load() reads astro-obs.wasm from the package.
const astro = await load();
console.log(astro.version);
console.log(astro.f64.airmassPlaneParallel(0.5)); // zenith distance in radians
try {
  astro.f64.airmassPlaneParallel(Number.NaN);
} catch (e) {
  if (e instanceof AstroObsError) console.log(e.code, e.input);
}
```

`load(bytes)` takes the bytes (or a compiled `WebAssembly.Module`) of a module that you load
yourself. In a browser, `load()` fetches `astro-obs.wasm` next to `astro-obs.js`.

The function list, the units and the status codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-astro-obs-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

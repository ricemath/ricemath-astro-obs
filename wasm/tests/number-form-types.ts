// Given the package declarations, when TypeScript checks callers, then every input and output has its number form.
import type { AstroObs, Ratio, RatioInput, LineFit } from "../js/astro-obs.js";

declare const astro: AstroObs;
const input: RatioInput = { num: 2n, den: 3n };
const exact: Ratio = astro.f64.plateScaleRatio(input);
const integer: Ratio = astro.f32.plateScaleI64(2n);
const rounded: number = astro.f64.airmassPlaneParallelRatio(0n);
const single: number = astro.f64.plateScaleF32(2);
const fit: LineFit = astro.f64.langleyFitRatio([1n, 2n], [12n, 13n]);
const configured: number = astro.f64.abMagnitudeWithRatio(new astro.Settings(), 3631n);
void [exact, integer, rounded, single, fit, configured];
// @ts-expect-error A ratio input cannot silently round an ordinary number.
astro.f64.plateScaleRatio(2);
// @ts-expect-error An integer input must be a bigint, not a ratio record.
astro.f64.plateScaleI64(input);
// @ts-expect-error Both parts of the ratio must be bigint values.
astro.f64.plateScaleRatio({ num: 1n, den: 2 });
// @ts-expect-error Exact ratio outputs are records, not rounded numbers.
const wrongOutput: number = astro.f64.plateScaleRatio(2n);
void wrongOutput;

// Shared validation and dispatch for the generated number forms.
import { NUMBER_FORMS, exactFormula } from "./number-forms.js";

/** @param {bigint} a @param {bigint} b */
function gcd(a, b) {
  a = a < 0n ? -a : a;
  b = b < 0n ? -b : b;
  while (b !== 0n) [a, b] = [b, a % b];
  return a;
}

/** @param {{ num: bigint, den: bigint }} value */
function reduce({ num, den }) {
  if (den === 0n) throw new RangeError("zero denominator");
  const factor = gcd(num, den) * (den < 0n ? -1n : 1n);
  return Object.freeze({ num: num / factor, den: den / factor });
}

/** @param {any} value */
function integer(value) {
  if (typeof value !== "bigint") throw new TypeError("expected a bigint");
  if (value < -(2n ** 63n) || value >= 2n ** 63n) throw new RangeError("integer outside signed 64-bit range");
  return value;
}

/** @param {any} value @param {boolean} whole */
function ratio(value, whole) {
  if (typeof value === "bigint" || whole) return reduce({ num: integer(value), den: 1n });
  if (value === null || typeof value !== "object") throw new TypeError("expected a bigint or { num, den }");
  return reduce({ num: integer(value.num), den: integer(value.den) });
}

/** @param {{ num: bigint, den: bigint }} value @param {boolean} exact */
function rounded(value, exact) {
  const { num, den } = value;
  if (!exact && den === 1n && BigInt(Number(num)) !== num) {
    throw new RangeError("integer is not exactly representable as a number");
  }
  return Number(num) / Number(den);
}

/** @param {{ num: bigint, den: bigint }} a @param {{ num: bigint, den: bigint }} b */
function multiply(a, b) {
  return reduce({ num: a.num * b.num, den: a.den * b.den });
}

/** @param {{ num: bigint, den: bigint }} a @param {{ num: bigint, den: bigint }} b */
function divide(a, b) {
  return reduce({ num: a.num * b.den, den: a.den * b.num });
}

/** @param {any} value */
function single(value) {
  if (typeof value !== "number") throw new TypeError("expected a number");
  return Math.fround(value);
}

/** Install all forms before the public precision objects are frozen.
 * @param {Record<string, any>} api @param {Record<string, any>} f64 @param {Record<string, any>} f32
 */
export function installNumberForms(api, f64, f32) {
  for (const row of NUMBER_FORMS) {
    const [member, skip, suffixes, settings, exact] = /** @type {[string, number, string[], boolean, boolean]} */ (row);
    for (const suffix of suffixes) {
      Object.defineProperty(api, member + suffix, {
        enumerable: !settings,
        value: (/** @type {any[]} */ ...args) => {
          const expected = f64[member].length;
          // Scalar wrappers use rest parameters; the generated types give their argument count.
          if (expected > 0 && args.length !== expected) throw new TypeError("wrong argument count");
          const converted = args.map((a, i) => {
            if (i < skip) return a;
            const convert = (/** @type {any} */ v) => suffix === "F32" ? single(v) : ratio(v, suffix === "I64");
            return Array.isArray(a) || ArrayBuffer.isView(a) ? Array.from(/** @type {any} */ (a), convert) : convert(a);
          });
          if (suffix === "F32") return f32[member](...converted);
          const plain = converted.map((a, i) => i < skip ? a : Array.isArray(a) ? a.map((v) => rounded(v, exact)) : rounded(a, exact));
          const result = f64[member](...plain);
          return exact ? exactFormula(member, converted.slice(skip), multiply, divide) : result;
        },
      });
    }
  }
}

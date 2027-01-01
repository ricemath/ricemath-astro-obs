// JavaScript wrapper of the astro-obs WebAssembly module. ES module for Node 22 and browsers.
// Plain floating-point results come from the module.
import { installNumberForms } from "./number-form-runtime.js";

/** @typedef {{slope: number, intercept: number}} LineFit */

/** Status codes: the C kinds and 100 for an unknown name or a wrong argument count. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  UNKNOWN_ERROR: 5,
  BAD_CALL: 100,
});

/** Error of a call. */
export class AstroObsError extends Error {
  /**
   * @param {number} status The status the module returned.
   * @param {string} code The name of the status.
   * @param {string} input The name of the input in the detail record; empty if none.
   * @param {string} reason The reason in the detail record.
   */
  constructor(status, code, input, reason) {
    super(`${code} (status ${status})${input ? ` input ${input}` : ""}: ${reason}`);
    this.name = "AstroObsError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** Error of a config call: the kind name, the line (0 for a call of `set`) and the byte range. */
export class SettingsConfigError extends Error {
  /**
   * @param {string} kind The name of the kind, such as `UnknownKey`.
   * @param {string} reason The text of the kind.
   * @param {number} line
   * @param {number} start
   * @param {number} end
   */
  constructor(kind, reason, line, start, end) {
    super(`${kind}: ${reason} (line ${line}, bytes ${start} to ${end})`);
    this.name = "SettingsConfigError";
    this.kind = kind;
    this.reason = reason;
    this.line = line;
    this.start = start;
    this.end = end;
  }
}

/** The kinds of a config error, in the order of the module. */
const CONFIG_KINDS = [
  "UnknownKey",
  "UnknownSet",
  "BadNumber",
  "OutOfRange",
  "NegativeStdDev",
  "BadSyntax",
  "TooDeep",
  "DuplicateKey",
  "DuplicateSection",
  "NotSupported",
];

/**
 * The `_with` forms: member, function number, argument names. The record gives the other arguments.
 * @type {ReadonlyArray<readonly [string, number, string]>}
 */
const WITH_TABLE = [
  ["abMagnitudeWith", 23, "flux_density"],
  ["fluxDensityFromAbWith", 24, "magnitude"],
  ["stMagnitudeWith", 25, "flux_density"],
  ["fluxDensityFromStWith", 26, "magnitude"],
  ["rayleighOpticalDepthWith", 41, "tau_ref wavelength wavelength_ref pressure pressure_ref"],
  ["dawesLimitWith", 53, "aperture"],
  ["seeingFwhmFriedWith", 54, "wavelength r0"],
  ["seeingFwhmPowerWith", 55, "fwhm_ref wavelength reference_wavelength"],
  ["dustExtinctionRatioWith", 61, "wavelength_um"],
  ["dustExtinctionCoefficientWith", 62, "wavelength_um"],
  ["dustExtinctionMagnitudeWith", 63, "wavelength_um colour_excess"],
  ["stellarColourExcessWith", 66, "nebular_colour_excess"],
  ["airRefractivityWith", 67, "vacuum_wavelength"],
  ["airWavelengthFromVacuumWith", 68, "vacuum_wavelength"],
  ["vacuumWavelengthFromAirWith", 69, "air_wavelength"],
  ["velocityFromRedshiftWith", 70, "redshift"],
  ["redshiftFromVelocityWith", 71, "velocity_km_s"],
  ["velocityFromWavelengthWith", 72, "wavelength rest_wavelength"],
];

/**
 * One row for each member: member, function name, argument names. A name that ends in `[]` is
 * a list of numbers; `langley_fit` sends the count first.
 * @type {ReadonlyArray<readonly [string, string, string]>}
 */
const TABLE = [
  ["ozoneColumnFromDobson", "ozone_column_from_dobson", "dobson"],
  ["ozoneOpticalDepth", "ozone_optical_depth", "cross_section dobson"],
  ["ozoneExtinctionMagnitude", "ozone_extinction_magnitude", "optical_depth airmass"],
  ["ozoneCrossSectionInterpolated", "ozone_cross_section_interpolated", "wavelengths[] cross_sections[] wavelength"],
  ["ozoneOpticalDepthFromTable", "ozone_optical_depth_from_table", "wavelengths[] cross_sections[] wavelength dobson"],
  ["airmassPlaneParallel", "airmass_plane_parallel", "zenith"],
  ["airmassSpherical", "airmass_spherical", "zenith radius_ratio"],
  ["airmassExponential", "airmass_exponential", "zenith radius_ratio"],
  ["airmassYoungIrvine", "airmass_young_irvine", "zenith"],
  ["airmassHardie", "airmass_hardie", "zenith"],
  ["airmassRozenberg", "airmass_rozenberg", "zenith"],
  ["airmassKastenYoung", "airmass_kasten_young", "zenith"],
  ["airmassYoung", "airmass_young", "zenith"],
  ["airmassPickering", "airmass_pickering", "zenith"],
  ["refractionFromApparent", "refraction_from_apparent", "apparent_zenith index"],
  ["refractionFromTrue", "refraction_from_true", "true_zenith index"],
  ["differentialRefraction", "differential_refraction", "true_zenith index_1 index_2"],
  ["refractionTanSeries", "refraction_tan_series", "apparent_zenith a b"],
  ["zenithDistance", "zenith_distance", "hour_angle declination latitude"],
  ["parallacticAngle", "parallactic_angle", "hour_angle declination latitude"],
  ["hourAngleAtZenithDistance", "hour_angle_at_zenith_distance", "zenith declination latitude"],
  ["observedMagnitude", "observed_magnitude", "magnitude coefficient airmass"],
  ["extraAtmosphericMagnitude", "extra_atmospheric_magnitude", "magnitude coefficient airmass"],
  ["transmission", "transmission", "optical_depth airmass"],
  ["extinctionFromOpticalDepth", "extinction_from_optical_depth", "optical_depth"],
  ["opticalDepthFromExtinction", "optical_depth_from_extinction", "coefficient"],
  ["magnitudeFromFluxRatio", "magnitude_from_flux_ratio", "ratio"],
  ["fluxRatioFromMagnitude", "flux_ratio_from_magnitude", "magnitude_difference"],
  ["magnitudeSum", "magnitude_sum", "magnitude_1 magnitude_2"],
  ["distanceModulus", "distance_modulus", "distance_pc"],
  ["distanceFromModulus", "distance_from_modulus", "modulus"],
  ["absoluteMagnitude", "absolute_magnitude", "magnitude distance_pc"],
  ["magnitudePerPixel", "magnitude_per_pixel", "surface_brightness pixel_area"],
  ["countRate", "count_rate", "magnitude zero_point"],
  ["abMagnitude", "ab_magnitude", "flux_density"],
  ["fluxDensityFromAb", "flux_density_from_ab", "magnitude"],
  ["stMagnitude", "st_magnitude", "flux_density"],
  ["fluxDensityFromSt", "flux_density_from_st", "magnitude"],
  ["fluxNuFromLambda", "flux_nu_from_lambda", "flux_density wavelength"],
  ["fluxLambdaFromNu", "flux_lambda_from_nu", "flux_density wavelength"],
  ["plateScale", "plate_scale", "focal_length"],
  ["angularSize", "angular_size", "size focal_length"],
  ["sizeFromAngle", "size_from_angle", "angle focal_length"],
  ["focalPlaneAngle", "focal_plane_angle", "offset focal_length"],
  ["focalPlaneOffset", "focal_plane_offset", "angle focal_length"],
  ["diffractionLimit", "diffraction_limit", "wavelength aperture"],
  ["dawesLimit", "dawes_limit", "aperture"],
  ["seeingFwhmFried", "seeing_fwhm_fried", "wavelength r0"],
  ["seeingFwhmPower", "seeing_fwhm_power", "fwhm_ref wavelength reference_wavelength"],
  ["signalToNoise", "signal_to_noise", "source_rate sky_rate dark_rate read_noise pixels exposure"],
  ["exposureTime", "exposure_time", "snr source_rate sky_rate dark_rate read_noise pixels"],
  ["limitingSourceRate", "limiting_source_rate", "snr exposure sky_rate dark_rate read_noise pixels"],
  ["langleyFit", "langley_fit", "airmass[] magnitude[]"],
  ["opticalDepthPowerLaw", "optical_depth_power_law", "tau_ref wavelength wavelength_ref exponent"],
  ["angstromExponent", "angstrom_exponent", "tau_1 wavelength_1 tau_2 wavelength_2"],
  ["rayleighOpticalDepth", "rayleigh_optical_depth", "tau_ref wavelength wavelength_ref pressure pressure_ref"],
  ["zenithDistanceRate", "zenith_distance_rate", "hour_angle declination latitude"],
  ["parallacticAngleRate", "parallactic_angle_rate", "hour_angle declination latitude"],
  ["magnitudeTotal", "magnitude_total", "magnitudes[]"],
  ["surfaceBrightness", "surface_brightness", "magnitude pixel_area"],
  ["apparentMagnitude", "apparent_magnitude", "absolute distance_pc"],
  ["magnitudeErrorFromSnr", "magnitude_error_from_snr", "snr"],
  ["refractionShellFromApparent", "refraction_shell_from_apparent", "apparent_zenith index radius_ratio"],
  ["refractionShellFromTrue", "refraction_shell_from_true", "true_zenith index radius_ratio"],
  ["signalToNoiseCcd", "signal_to_noise_ccd", "source_rate sky_rate dark_rate read_noise digitization_noise pixels sky_pixels exposure"],
  ["exposureTimeCcd", "exposure_time_ccd", "snr source_rate sky_rate dark_rate read_noise digitization_noise pixels sky_pixels"],
  ["limitingSourceRateCcd", "limiting_source_rate_ccd", "snr exposure sky_rate dark_rate read_noise digitization_noise pixels sky_pixels"],
  ["dustExtinctionRatio", "dust_extinction_ratio", "curve wavelength_um r_v"],
  ["dustExtinctionCoefficient", "dust_extinction_coefficient", "curve wavelength_um r_v"],
  ["dustExtinctionMagnitude", "dust_extinction_magnitude", "curve wavelength_um r_v colour_excess"],
  ["fluxCorrectedForExtinction", "flux_corrected_for_extinction", "flux extinction_magnitude"],
  ["colourExcessFromLineRatio", "colour_excess_from_line_ratio", "observed_ratio intrinsic_ratio k_numerator k_denominator"],
  ["stellarColourExcess", "stellar_colour_excess", "nebular_colour_excess stellar_to_nebular"],
  ["airRefractivity", "air_refractivity", "set vacuum_wavelength"],
  ["airWavelengthFromVacuum", "air_wavelength_from_vacuum", "set vacuum_wavelength"],
  ["vacuumWavelengthFromAir", "vacuum_wavelength_from_air", "set air_wavelength"],
  ["velocityFromRedshift", "velocity_from_redshift", "convention redshift"],
  ["redshiftFromVelocity", "redshift_from_velocity", "convention velocity_km_s"],
  ["velocityFromWavelength", "velocity_from_wavelength", "convention wavelength rest_wavelength"],
  ["lineWidthKmS", "line_width_km_s", "width wavelength"],
  ["lineWidthIntrinsic", "line_width_intrinsic", "observed_width instrumental_width"],
  ["kCorrectionPowerLaw", "k_correction_power_law", "redshift spectral_index"],
  ["log10NuLNu", "log10_nu_l_nu", "flux_density_jy wavelength luminosity_distance_pc"],
];

/**
 * Field names of a result struct, by function name. Other functions give one number.
 * @type {Partial<Record<string, readonly string[]>>}
 */
const STRUCTS = { langley_fit: ["slope", "intercept"] };

// Layout of the C detail record in the module (32-bit address space).
const DETAIL = { code: 0, field: 48, fieldLen: 32, reason: 80, reasonLen: 128 };

/** File name of the module in the npm package, next to this file. */
const WASM_FILE = "astro-obs.wasm";

/**
 * Reads the packaged module: with node:fs/promises for a file URL (Node), with fetch otherwise.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers: browsers and the type check without Node types do not resolve them.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: status ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module and returns the API. With no argument it loads the module file of the package.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  const input = source ?? (await packagedBytes());
  const module =
    input instanceof WebAssembly.Module
      ? input
      : await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module, {});
  const ex = /** @type {any} */ (instance.exports);
  const memory = /** @type {WebAssembly.Memory} */ (ex.memory);
  const decoder = new TextDecoder();

  /** @param {number} address @param {number} max */
  const text = (address, max) => {
    if (address === 0) return "";
    const bytes = new Uint8Array(memory.buffer, address, max);
    let end = bytes.indexOf(0);
    if (end < 0) end = max;
    return decoder.decode(bytes.subarray(0, end));
  };
  /** @param {number} address */
  const cstr = (address) => text(address, memory.buffer.byteLength - address);

  const count = ex.rm_astroobs_wasm_function_count();
  /** @type {Record<string, number>} */
  const numbers = {};
  const names = [];
  for (let i = 0; i < count; i += 1) {
    const name = cstr(ex.rm_astroobs_wasm_function_name(i));
    numbers[name] = i;
    names.push(name);
  }
  const functionNames = Object.freeze(names);

  /** @param {number} status @returns {AstroObsError} */
  const fault = (status) => {
    const code = cstr(ex.rm_astroobs_wasm_status_name(status));
    if (status === STATUS.BAD_CALL) return new AstroObsError(status, code || "BAD_CALL", "", "");
    const base = ex.rm_astroobs_wasm_error_ptr();
    const view = new DataView(memory.buffer);
    const detailCode = base ? view.getInt32(base + DETAIL.code, true) : status;
    const input = base ? text(base + DETAIL.field, DETAIL.fieldLen) : "";
    const reason = base ? text(base + DETAIL.reason, DETAIL.reasonLen) : "";
    return new AstroObsError(detailCode || status, code, input, reason);
  };

  /** @param {string} callName @param {string} name @param {readonly number[]} args */
  const run = (callName, name, args) => {
    const number = numbers[name];
    if (typeof name !== "string" || !Object.hasOwn(numbers, name)) {
      throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", `unknown function ${String(name)}`);
    }
    const address = ex.rm_astroobs_wasm_args(args.length);
    if (address === 0 && args.length > 0) {
      throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "too many arguments");
    }
    // The view is made after the export call: the memory can grow.
    new Float64Array(memory.buffer, address, args.length).set(args);
    const status = ex[callName](number);
    if (status !== 0) throw fault(status);
    const length = ex.rm_astroobs_wasm_result_len();
    const out = Array.from(new Float64Array(memory.buffer, ex.rm_astroobs_wasm_result_ptr(), length));
    const fields = STRUCTS[name];
    if (fields) return Object.freeze(Object.fromEntries(fields.map((f, i) => [f, out[i]])));
    return out[0];
  };

  /**
   * True for an object that a RiceMath Uncertain type makes: it carries correlations that a
   * { value, stdDev } record cannot hold.
   * @param {any} x
   */
  const isRiceMathUncertain = (x) =>
    x !== null &&
    typeof x === "object" &&
    (x[Symbol.for("ricemath.uncertain")] === true || x.constructor?.name === "Uncertain");

  /** @param {any} x */
  const isRecord = (x) => x !== null && typeof x === "object" && "value" in x && "stdDev" in x;

  /**
   * Measured call: values, then standard deviations, through the module. Inputs are independent.
   * @param {string} callName @param {string} name @param {string} argNames
   * @param {readonly any[]} args @param {boolean} single The f32 lane: the value is the f32 result.
   */
  const measured = (callName, name, argNames, args, single) => {
    const inputs = argNames.split(" ");
    const values = [];
    const deviations = [];
    for (const [i, arg] of args.entries()) {
      if (isRiceMathUncertain(arg)) {
        throw new TypeError(
          `argument ${i + 1} (${inputs[i] ?? i}) is a RiceMath Uncertain object: its correlations are lost in a { value, stdDev } record; pass { value, stdDev } records for independent inputs, or use the gradient`,
        );
      }
      const record = isRecord(arg);
      const sd = record ? arg.stdDev : 0;
      if (typeof sd !== "number" || !(Number.isFinite(sd) && sd >= 0)) {
        throw new AstroObsError(
          STATUS.INVALID_INPUT,
          "INVALID_INPUT",
          inputs[i] ?? "",
          "std_dev is negative, infinite or NaN",
        );
      }
      const v = Number(record ? arg.value : arg);
      values.push(single ? Math.fround(v) : v);
      deviations.push(sd);
    }
    const plain = single ? run(callName, name, values) : undefined;
    const all = [...values, ...deviations];
    const address = ex.rm_astroobs_wasm_args(all.length);
    if (address === 0 && all.length > 0) {
      throw new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "too many arguments");
    }
    new Float64Array(memory.buffer, address, all.length).set(all);
    const status = ex.rm_astroobs_wasm_call_u(numbers[name]);
    if (status !== 0) throw fault(status);
    const out = Array.from(
      new Float64Array(memory.buffer, ex.rm_astroobs_wasm_result_ptr(), ex.rm_astroobs_wasm_result_len()),
    );
    const [kind, value, sd, warning] = out;
    const gradient = out.slice(4);
    const nominal = single ? /** @type {number} */ (plain) : /** @type {number} */ (value);
    if (kind === 1) {
      const base = ex.rm_astroobs_wasm_error_ptr();
      const reason = text(base + DETAIL.reason, DETAIL.reasonLen);
      return Object.freeze({
        value: nominal,
        stdDev: null,
        gradient: null,
        warnings: Object.freeze([]),
        unavailable: Object.freeze({ stdDev: reason, gradient: reason }),
      });
    }
    const warnings = [];
    if (warning) {
      const input = inputs[/** @type {number} */ (warning) - 1] ?? "";
      warnings.push(Object.freeze({ kind: "near_limit", input }));
      console.warn(`near_limit: the 2 standard deviation interval of input ${input} leaves its range`);
    }
    return Object.freeze({
      value: nominal,
      stdDev: sd,
      gradient: Object.freeze(gradient),
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze({}),
    });
  };

  const encoder = new TextEncoder();
  /**
   * Writes the parts one after the other into the text buffer of the module.
   * @param {...string} parts @returns {number[]} The byte length of each part.
   */
  const putText = (...parts) => {
    const bytes = parts.map((p) => encoder.encode(p));
    const total = bytes.reduce((n, b) => n + b.length, 0);
    const address = ex.rm_astroobs_wasm_text(total);
    const view = new Uint8Array(memory.buffer, address, total);
    let at = 0;
    for (const b of bytes) {
      view.set(b, at);
      at += b.length;
    }
    return bytes.map((b) => b.length);
  };
  const outText = () => {
    const length = ex.rm_astroobs_wasm_settings_out_len();
    return decoder.decode(new Uint8Array(memory.buffer, ex.rm_astroobs_wasm_settings_out_ptr(), length));
  };
  /** @param {number} status */
  const configFault = (status) => {
    if (status < 200) return new AstroObsError(STATUS.BAD_CALL, "BAD_CALL", "", "bad settings handle or text");
    const kind = status - 200;
    ex.rm_astroobs_wasm_settings_kind_text(kind);
    return new SettingsConfigError(
      CONFIG_KINDS[kind] ?? "Unknown",
      outText(),
      ex.rm_astroobs_wasm_settings_error(1),
      ex.rm_astroobs_wasm_settings_error(2),
      ex.rm_astroobs_wasm_settings_error(3),
    );
  };
  /** @param {number} status */
  const check = (status) => {
    if (status !== 0) throw configFault(status);
  };

  /** The settings record of the library: cited defaults that a user can change. It reads no file. */
  class Settings {
    #handle;
    constructor() {
      this.#handle = ex.rm_astroobs_wasm_settings_new();
    }
    /** @param {string} text A `.yml` text. @returns {Settings} The defaults with the text applied. */
    static fromYaml(text) {
      const s = new Settings();
      s.applyYaml(text);
      return s;
    }
    /** @param {string} text A `.env` text. @returns {Settings} */
    static fromEnvText(text) {
      const s = new Settings();
      s.applyEnvText(text);
      return s;
    }
    /** The handle of the record in the module. */
    get handle() {
      return this.#handle;
    }
    /** @param {string} key @returns {number} */
    get(key) {
      putText(key);
      check(ex.rm_astroobs_wasm_settings_get(this.#handle));
      return ex.rm_astroobs_wasm_settings_value();
    }
    /** @param {string} key @param {number} value */
    set(key, value) {
      putText(key);
      check(ex.rm_astroobs_wasm_settings_set(this.#handle, value));
    }
    /** @param {string} key @param {string} name */
    setNamed(key, name) {
      const [n] = putText(key, name);
      check(ex.rm_astroobs_wasm_settings_set_named(this.#handle, /** @type {number} */ (n)));
    }
    /** @param {string} key @returns {string} */
    getNamed(key) {
      putText(key);
      check(ex.rm_astroobs_wasm_settings_get_named(this.#handle));
      return outText();
    }
    /** @param {string} text @returns {number} The count of the keys that were set. */
    applyYaml(text) {
      putText(text);
      check(ex.rm_astroobs_wasm_settings_apply(this.#handle, 0));
      return ex.rm_astroobs_wasm_settings_value();
    }
    /** @param {string} text @returns {number} The count of the keys that were set. */
    applyEnvText(text) {
      putText(text);
      check(ex.rm_astroobs_wasm_settings_apply(this.#handle, 1));
      return ex.rm_astroobs_wasm_settings_value();
    }
    /** @returns {string} The `.yml` text of the record. */
    yaml() {
      check(ex.rm_astroobs_wasm_settings_yaml(this.#handle));
      return outText();
    }
    /** @returns {bigint} The 64 bit fingerprint of the written text. */
    fingerprint() {
      return BigInt.asUintN(64, ex.rm_astroobs_wasm_settings_fingerprint(this.#handle));
    }
  }

  /** @param {number} number @param {Settings} settings @param {readonly number[]} args @param {boolean} single */
  const runWith = (number, settings, args, single) => {
    if (!(settings instanceof Settings)) throw new TypeError("the first argument is a Settings object");
    const address = ex.rm_astroobs_wasm_args(args.length);
    new Float64Array(memory.buffer, address, args.length).set(args);
    const status = ex.rm_astroobs_wasm_call_with(settings.handle, number);
    if (status !== 0) throw fault(status);
    const value = /** @type {number} */ (new Float64Array(memory.buffer, ex.rm_astroobs_wasm_result_ptr(), 1)[0]);
    return single ? Math.fround(value) : value;
  };

  /** @param {string} callName */
  const precision = (callName) => {
    /** @type {Record<string, any>} */
    const api = {
      call: (/** @type {string} */ name, /** @type {readonly number[]} */ args) => run(callName, name, args),
    };
    for (const [member, name, argNames] of TABLE) {
      const lists = argNames.split(" ").filter((a) => a.endsWith("[]")).length;
      api[member] =
        name === "langley_fit"
          ? (/** @type {readonly number[]} */ x, /** @type {readonly number[]} */ y) =>
              run(callName, name, [x.length, ...x, ...y])
          : name === "ozone_cross_section_interpolated" || name === "ozone_optical_depth_from_table"
            ? (/** @type {readonly number[]} */ x, /** @type {readonly number[]} */ y, /** @type {number[]} */ ...tail) =>
                run(callName, name, [x.length, y.length, ...x, ...y, ...tail])
          : lists > 0
            ? (/** @type {readonly number[]} */ list) => run(callName, name, [...list])
            : (/** @type {any[]} */ ...args) => {
                // The numeric path first; a record is looked for only at a non-number.
                for (let i = 0; i < args.length; i += 1) {
                  const arg = args[i];
                  if (typeof arg !== "number" && (isRecord(arg) || isRiceMathUncertain(arg))) {
                    return measured(callName, name, argNames, args, callName.endsWith("_f32"));
                  }
                }
                return run(callName, name, args);
              };
    }
    for (const [member, number] of WITH_TABLE) {
      // Not enumerable: the list of the plain functions (Object.keys) stays the list of FUNCTION_NAMES.
      Object.defineProperty(api, member, {
        enumerable: false,
        value: (/** @type {Settings} */ settings, /** @type {number[]} */ ...args) =>
          runWith(number, settings, args.map((a) => (callName.endsWith("_f32") ? Math.fround(a) : a)), callName.endsWith("_f32")),
      });
    }
    return api;
  };

  const f64 = precision("rm_astroobs_wasm_call");
  const f32 = precision("rm_astroobs_wasm_call_f32");
  installNumberForms(f64, f64, f32);
  installNumberForms(f32, f64, f32);

  return Object.freeze({
    version: cstr(ex.rm_astroobs_wasm_version()),
    exports: ex,
    Settings,
    functionNames,
    f64: Object.freeze(f64),
    f32: Object.freeze(f32),
  });
}

import type { NumberForms } from "./number-form-types.js";
export type { Ratio, RatioInput } from "./number-form-types.js";
// Declarations of astro-obs.js, written by hand.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  UNKNOWN_ERROR: 5;
  BAD_CALL: 100;
}>;

export class AstroObsError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}

export class SettingsConfigError extends Error {
  constructor(kind: string, reason: string, line: number, start: number, end: number);
  kind: string;
  reason: string;
  /** The line of the text, first line 1; 0 for a call of `set`. */
  line: number;
  /** Start byte of the key or value. */
  start: number;
  /** End byte (excluded) of the key or value. */
  end: number;
}

/** The settings record: cited defaults that a user can change. It reads no file. */
export interface Settings {
  readonly handle: number;
  get(key: string): number;
  set(key: string, value: number): void;
  setNamed(key: string, name: string): void;
  getNamed(key: string): string;
  applyYaml(text: string): number;
  applyEnvText(text: string): number;
  yaml(): string;
  fingerprint(): bigint;
}

export interface SettingsConstructor {
  new (): Settings;
  fromYaml(text: string): Settings;
  fromEnvText(text: string): Settings;
}

export type LineFit = Readonly<{ slope: number; intercept: number }>;

/** A measured number: a value and its standard deviation (same unit), independent of the others. */
export type Measurement = Readonly<{ value: number; stdDev: number }>;

/** A plain number or a measured number. A call with any measured argument returns a MeasuredResult. */
export type Measurable = number | Measurement;

export type Warning = Readonly<{ kind: "near_limit"; input: string }>;

/** Result of a call with a measured argument; stdDev and gradient are null when unavailable. */
export type MeasuredResult = Readonly<{
  value: number;
  stdDev: number | null;
  /** Partial derivatives of the value, one for each input in argument order. */
  gradient: readonly number[] | null;
  warnings: readonly Warning[];
  unavailable: Readonly<{ stdDev?: string; gradient?: string }>;
}>;

/** The functions that take a settings record as the first argument. */
export interface WithFunctions {
  abMagnitudeWith(settings: Settings, fluxDensity: number): number;
  fluxDensityFromAbWith(settings: Settings, magnitude: number): number;
  stMagnitudeWith(settings: Settings, fluxDensity: number): number;
  fluxDensityFromStWith(settings: Settings, magnitude: number): number;
  rayleighOpticalDepthWith(settings: Settings, tauRef: number, wavelength: number, wavelengthRef: number, pressure: number, pressureRef: number): number;
  dawesLimitWith(settings: Settings, aperture: number): number;
  seeingFwhmFriedWith(settings: Settings, wavelength: number, r0: number): number;
  seeingFwhmPowerWith(settings: Settings, fwhmRef: number, wavelength: number, referenceWavelength: number): number;
  dustExtinctionRatioWith(settings: Settings, wavelengthUm: number): number;
  dustExtinctionCoefficientWith(settings: Settings, wavelengthUm: number): number;
  dustExtinctionMagnitudeWith(settings: Settings, wavelengthUm: number, colourExcess: number): number;
  stellarColourExcessWith(settings: Settings, nebularColourExcess: number): number;
  airRefractivityWith(settings: Settings, vacuumWavelength: number): number;
  airWavelengthFromVacuumWith(settings: Settings, vacuumWavelength: number): number;
  vacuumWavelengthFromAirWith(settings: Settings, airWavelength: number): number;
  velocityFromRedshiftWith(settings: Settings, redshift: number): number;
  redshiftFromVelocityWith(settings: Settings, velocityKmS: number): number;
  velocityFromWavelengthWith(settings: Settings, wavelength: number, restWavelength: number): number;
}

export interface Functions extends NumberForms {
  ozoneColumnFromDobson(dobson: number): number;
  ozoneColumnFromDobson(dobson: Measurable): MeasuredResult;
  ozoneOpticalDepth(crossSection: number, dobson: number): number;
  ozoneOpticalDepth(crossSection: Measurable, dobson: Measurable): MeasuredResult;
  ozoneExtinctionMagnitude(opticalDepth: number, airmass: number): number;
  ozoneExtinctionMagnitude(opticalDepth: Measurable, airmass: Measurable): MeasuredResult;
  ozoneCrossSectionInterpolated(wavelengths: readonly number[], crossSections: readonly number[], wavelength: number): number;
  ozoneOpticalDepthFromTable(wavelengths: readonly number[], crossSections: readonly number[], wavelength: number, dobson: number): number;
  airmassPlaneParallel(zenith: number): number;
  airmassPlaneParallel(zenith: Measurable): MeasuredResult;
  airmassSpherical(zenith: number, radiusRatio: number): number;
  airmassSpherical(zenith: Measurable, radiusRatio: Measurable): MeasuredResult;
  airmassExponential(zenith: number, radiusRatio: number): number;
  airmassExponential(zenith: Measurable, radiusRatio: Measurable): MeasuredResult;
  airmassYoungIrvine(zenith: number): number;
  airmassYoungIrvine(zenith: Measurable): MeasuredResult;
  airmassHardie(zenith: number): number;
  airmassHardie(zenith: Measurable): MeasuredResult;
  airmassRozenberg(zenith: number): number;
  airmassRozenberg(zenith: Measurable): MeasuredResult;
  airmassKastenYoung(zenith: number): number;
  airmassKastenYoung(zenith: Measurable): MeasuredResult;
  airmassYoung(zenith: number): number;
  airmassYoung(zenith: Measurable): MeasuredResult;
  airmassPickering(zenith: number): number;
  airmassPickering(zenith: Measurable): MeasuredResult;
  refractionFromApparent(apparentZenith: number, index: number): number;
  refractionFromApparent(apparentZenith: Measurable, index: Measurable): MeasuredResult;
  refractionFromTrue(trueZenith: number, index: number): number;
  refractionFromTrue(trueZenith: Measurable, index: Measurable): MeasuredResult;
  differentialRefraction(trueZenith: number, index1: number, index2: number): number;
  differentialRefraction(trueZenith: Measurable, index1: Measurable, index2: Measurable): MeasuredResult;
  refractionTanSeries(apparentZenith: number, a: number, b: number): number;
  refractionTanSeries(apparentZenith: Measurable, a: Measurable, b: Measurable): MeasuredResult;
  zenithDistance(hourAngle: number, declination: number, latitude: number): number;
  zenithDistance(hourAngle: Measurable, declination: Measurable, latitude: Measurable): MeasuredResult;
  parallacticAngle(hourAngle: number, declination: number, latitude: number): number;
  parallacticAngle(hourAngle: Measurable, declination: Measurable, latitude: Measurable): MeasuredResult;
  hourAngleAtZenithDistance(zenith: number, declination: number, latitude: number): number;
  hourAngleAtZenithDistance(zenith: Measurable, declination: Measurable, latitude: Measurable): MeasuredResult;
  observedMagnitude(magnitude: number, coefficient: number, airmass: number): number;
  observedMagnitude(magnitude: Measurable, coefficient: Measurable, airmass: Measurable): MeasuredResult;
  extraAtmosphericMagnitude(magnitude: number, coefficient: number, airmass: number): number;
  extraAtmosphericMagnitude(magnitude: Measurable, coefficient: Measurable, airmass: Measurable): MeasuredResult;
  transmission(opticalDepth: number, airmass: number): number;
  transmission(opticalDepth: Measurable, airmass: Measurable): MeasuredResult;
  extinctionFromOpticalDepth(opticalDepth: number): number;
  extinctionFromOpticalDepth(opticalDepth: Measurable): MeasuredResult;
  opticalDepthFromExtinction(coefficient: number): number;
  opticalDepthFromExtinction(coefficient: Measurable): MeasuredResult;
  magnitudeFromFluxRatio(ratio: number): number;
  magnitudeFromFluxRatio(ratio: Measurable): MeasuredResult;
  fluxRatioFromMagnitude(magnitudeDifference: number): number;
  fluxRatioFromMagnitude(magnitudeDifference: Measurable): MeasuredResult;
  magnitudeSum(magnitude1: number, magnitude2: number): number;
  magnitudeSum(magnitude1: Measurable, magnitude2: Measurable): MeasuredResult;
  distanceModulus(distancePc: number): number;
  distanceModulus(distancePc: Measurable): MeasuredResult;
  distanceFromModulus(modulus: number): number;
  distanceFromModulus(modulus: Measurable): MeasuredResult;
  absoluteMagnitude(magnitude: number, distancePc: number): number;
  absoluteMagnitude(magnitude: Measurable, distancePc: Measurable): MeasuredResult;
  magnitudePerPixel(surfaceBrightness: number, pixelArea: number): number;
  magnitudePerPixel(surfaceBrightness: Measurable, pixelArea: Measurable): MeasuredResult;
  countRate(magnitude: number, zeroPoint: number): number;
  countRate(magnitude: Measurable, zeroPoint: Measurable): MeasuredResult;
  abMagnitude(fluxDensity: number): number;
  abMagnitude(fluxDensity: Measurable): MeasuredResult;
  fluxDensityFromAb(magnitude: number): number;
  fluxDensityFromAb(magnitude: Measurable): MeasuredResult;
  stMagnitude(fluxDensity: number): number;
  stMagnitude(fluxDensity: Measurable): MeasuredResult;
  fluxDensityFromSt(magnitude: number): number;
  fluxDensityFromSt(magnitude: Measurable): MeasuredResult;
  fluxNuFromLambda(fluxDensity: number, wavelength: number): number;
  fluxNuFromLambda(fluxDensity: Measurable, wavelength: Measurable): MeasuredResult;
  fluxLambdaFromNu(fluxDensity: number, wavelength: number): number;
  fluxLambdaFromNu(fluxDensity: Measurable, wavelength: Measurable): MeasuredResult;
  plateScale(focalLength: number): number;
  plateScale(focalLength: Measurable): MeasuredResult;
  angularSize(size: number, focalLength: number): number;
  angularSize(size: Measurable, focalLength: Measurable): MeasuredResult;
  sizeFromAngle(angle: number, focalLength: number): number;
  sizeFromAngle(angle: Measurable, focalLength: Measurable): MeasuredResult;
  focalPlaneAngle(offset: number, focalLength: number): number;
  focalPlaneAngle(offset: Measurable, focalLength: Measurable): MeasuredResult;
  focalPlaneOffset(angle: number, focalLength: number): number;
  focalPlaneOffset(angle: Measurable, focalLength: Measurable): MeasuredResult;
  diffractionLimit(wavelength: number, aperture: number): number;
  diffractionLimit(wavelength: Measurable, aperture: Measurable): MeasuredResult;
  dawesLimit(aperture: number): number;
  dawesLimit(aperture: Measurable): MeasuredResult;
  seeingFwhmFried(wavelength: number, r0: number): number;
  seeingFwhmFried(wavelength: Measurable, r0: Measurable): MeasuredResult;
  seeingFwhmPower(fwhmRef: number, wavelength: number, referenceWavelength: number): number;
  seeingFwhmPower(fwhmRef: Measurable, wavelength: Measurable, referenceWavelength: Measurable): MeasuredResult;
  signalToNoise(sourceRate: number, skyRate: number, darkRate: number, readNoise: number, pixels: number, exposure: number): number;
  signalToNoise(sourceRate: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, pixels: Measurable, exposure: Measurable): MeasuredResult;
  exposureTime(snr: number, sourceRate: number, skyRate: number, darkRate: number, readNoise: number, pixels: number): number;
  exposureTime(snr: Measurable, sourceRate: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, pixels: Measurable): MeasuredResult;
  limitingSourceRate(snr: number, exposure: number, skyRate: number, darkRate: number, readNoise: number, pixels: number): number;
  limitingSourceRate(snr: Measurable, exposure: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, pixels: Measurable): MeasuredResult;
  langleyFit(airmass: readonly number[], magnitude: readonly number[]): LineFit;
  opticalDepthPowerLaw(tauRef: number, wavelength: number, wavelengthRef: number, exponent: number): number;
  opticalDepthPowerLaw(tauRef: Measurable, wavelength: Measurable, wavelengthRef: Measurable, exponent: Measurable): MeasuredResult;
  angstromExponent(tau1: number, wavelength1: number, tau2: number, wavelength2: number): number;
  angstromExponent(tau1: Measurable, wavelength1: Measurable, tau2: Measurable, wavelength2: Measurable): MeasuredResult;
  rayleighOpticalDepth(tauRef: number, wavelength: number, wavelengthRef: number, pressure: number, pressureRef: number): number;
  rayleighOpticalDepth(tauRef: Measurable, wavelength: Measurable, wavelengthRef: Measurable, pressure: Measurable, pressureRef: Measurable): MeasuredResult;
  zenithDistanceRate(hourAngle: number, declination: number, latitude: number): number;
  zenithDistanceRate(hourAngle: Measurable, declination: Measurable, latitude: Measurable): MeasuredResult;
  parallacticAngleRate(hourAngle: number, declination: number, latitude: number): number;
  parallacticAngleRate(hourAngle: Measurable, declination: Measurable, latitude: Measurable): MeasuredResult;
  magnitudeTotal(magnitudes: readonly number[]): number;
  surfaceBrightness(magnitude: number, pixelArea: number): number;
  surfaceBrightness(magnitude: Measurable, pixelArea: Measurable): MeasuredResult;
  apparentMagnitude(absolute: number, distancePc: number): number;
  apparentMagnitude(absolute: Measurable, distancePc: Measurable): MeasuredResult;
  magnitudeErrorFromSnr(snr: number): number;
  magnitudeErrorFromSnr(snr: Measurable): MeasuredResult;
  refractionShellFromApparent(apparentZenith: number, index: number, radiusRatio: number): number;
  refractionShellFromApparent(apparentZenith: Measurable, index: Measurable, radiusRatio: Measurable): MeasuredResult;
  refractionShellFromTrue(trueZenith: number, index: number, radiusRatio: number): number;
  refractionShellFromTrue(trueZenith: Measurable, index: Measurable, radiusRatio: Measurable): MeasuredResult;
  signalToNoiseCcd(sourceRate: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number, exposure: number): number;
  signalToNoiseCcd(sourceRate: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, digitizationNoise: Measurable, pixels: Measurable, skyPixels: Measurable, exposure: Measurable): MeasuredResult;
  exposureTimeCcd(snr: number, sourceRate: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number): number;
  exposureTimeCcd(snr: Measurable, sourceRate: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, digitizationNoise: Measurable, pixels: Measurable, skyPixels: Measurable): MeasuredResult;
  limitingSourceRateCcd(snr: number, exposure: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number): number;
  limitingSourceRateCcd(snr: Measurable, exposure: Measurable, skyRate: Measurable, darkRate: Measurable, readNoise: Measurable, digitizationNoise: Measurable, pixels: Measurable, skyPixels: Measurable): MeasuredResult;
  dustExtinctionRatio(curve: number, wavelengthUm: number, rV: number): number;
  dustExtinctionCoefficient(curve: number, wavelengthUm: number, rV: number): number;
  dustExtinctionMagnitude(curve: number, wavelengthUm: number, rV: number, colourExcess: number): number;
  fluxCorrectedForExtinction(flux: number, extinctionMagnitude: number): number;
  colourExcessFromLineRatio(observedRatio: number, intrinsicRatio: number, kNumerator: number, kDenominator: number): number;
  stellarColourExcess(nebularColourExcess: number, stellarToNebular: number): number;
  airRefractivity(set: number, vacuumWavelength: number): number;
  airWavelengthFromVacuum(set: number, vacuumWavelength: number): number;
  vacuumWavelengthFromAir(set: number, airWavelength: number): number;
  velocityFromRedshift(convention: number, redshift: number): number;
  redshiftFromVelocity(convention: number, velocityKmS: number): number;
  velocityFromWavelength(convention: number, wavelength: number, restWavelength: number): number;
  lineWidthKmS(width: number, wavelength: number): number;
  lineWidthIntrinsic(observedWidth: number, instrumentalWidth: number): number;
  kCorrectionPowerLaw(redshift: number, spectralIndex: number): number;
  log10NuLNu(fluxDensityJy: number, wavelength: number, luminosityDistancePc: number): number;
}

export type Precision = Functions & WithFunctions & {
  call(name: string, args: readonly number[]): number | LineFit;
};

export interface AstroObs {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly Settings: SettingsConstructor;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** With no argument, loads astro-obs.wasm, the module file next to astro-obs.js in the package. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<AstroObs>;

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

export type LineFit = Readonly<{ slope: number; intercept: number }>;

export interface Functions {
  ozoneColumnFromDobson(dobson: number): number;
  ozoneOpticalDepth(crossSection: number, dobson: number): number;
  ozoneExtinctionMagnitude(opticalDepth: number, airmass: number): number;
  ozoneCrossSectionInterpolated(wavelengths: readonly number[], crossSections: readonly number[], wavelength: number): number;
  ozoneOpticalDepthFromTable(wavelengths: readonly number[], crossSections: readonly number[], wavelength: number, dobson: number): number;
  airmassPlaneParallel(zenith: number): number;
  airmassSpherical(zenith: number, radiusRatio: number): number;
  airmassExponential(zenith: number, radiusRatio: number): number;
  refractionFromApparent(apparentZenith: number, index: number): number;
  refractionFromTrue(trueZenith: number, index: number): number;
  differentialRefraction(trueZenith: number, index1: number, index2: number): number;
  refractionTanSeries(apparentZenith: number, a: number, b: number): number;
  zenithDistance(hourAngle: number, declination: number, latitude: number): number;
  parallacticAngle(hourAngle: number, declination: number, latitude: number): number;
  hourAngleAtZenithDistance(zenith: number, declination: number, latitude: number): number;
  observedMagnitude(magnitude: number, coefficient: number, airmass: number): number;
  extraAtmosphericMagnitude(magnitude: number, coefficient: number, airmass: number): number;
  transmission(opticalDepth: number, airmass: number): number;
  extinctionFromOpticalDepth(opticalDepth: number): number;
  opticalDepthFromExtinction(coefficient: number): number;
  magnitudeFromFluxRatio(ratio: number): number;
  fluxRatioFromMagnitude(magnitudeDifference: number): number;
  magnitudeSum(magnitude1: number, magnitude2: number): number;
  distanceModulus(distancePc: number): number;
  distanceFromModulus(modulus: number): number;
  absoluteMagnitude(magnitude: number, distancePc: number): number;
  magnitudePerPixel(surfaceBrightness: number, pixelArea: number): number;
  countRate(magnitude: number, zeroPoint: number): number;
  abMagnitude(fluxDensity: number): number;
  fluxDensityFromAb(magnitude: number): number;
  stMagnitude(fluxDensity: number): number;
  fluxDensityFromSt(magnitude: number): number;
  fluxNuFromLambda(fluxDensity: number, wavelength: number): number;
  fluxLambdaFromNu(fluxDensity: number, wavelength: number): number;
  plateScale(focalLength: number): number;
  angularSize(size: number, focalLength: number): number;
  sizeFromAngle(angle: number, focalLength: number): number;
  focalPlaneAngle(offset: number, focalLength: number): number;
  focalPlaneOffset(angle: number, focalLength: number): number;
  diffractionLimit(wavelength: number, aperture: number): number;
  dawesLimit(aperture: number): number;
  seeingFwhmFried(wavelength: number, r0: number): number;
  seeingFwhmPower(fwhmRef: number, wavelength: number, referenceWavelength: number): number;
  signalToNoise(sourceRate: number, skyRate: number, darkRate: number, readNoise: number, pixels: number, exposure: number): number;
  exposureTime(snr: number, sourceRate: number, skyRate: number, darkRate: number, readNoise: number, pixels: number): number;
  limitingSourceRate(snr: number, exposure: number, skyRate: number, darkRate: number, readNoise: number, pixels: number): number;
  langleyFit(airmass: readonly number[], magnitude: readonly number[]): LineFit;
  opticalDepthPowerLaw(tauRef: number, wavelength: number, wavelengthRef: number, exponent: number): number;
  angstromExponent(tau1: number, wavelength1: number, tau2: number, wavelength2: number): number;
  rayleighOpticalDepth(tauRef: number, wavelength: number, wavelengthRef: number, pressure: number, pressureRef: number): number;
  zenithDistanceRate(hourAngle: number, declination: number, latitude: number): number;
  parallacticAngleRate(hourAngle: number, declination: number, latitude: number): number;
  magnitudeTotal(magnitudes: readonly number[]): number;
  surfaceBrightness(magnitude: number, pixelArea: number): number;
  apparentMagnitude(absolute: number, distancePc: number): number;
  magnitudeErrorFromSnr(snr: number): number;
  refractionShellFromApparent(apparentZenith: number, index: number, radiusRatio: number): number;
  refractionShellFromTrue(trueZenith: number, index: number, radiusRatio: number): number;
  signalToNoiseCcd(sourceRate: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number, exposure: number): number;
  exposureTimeCcd(snr: number, sourceRate: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number): number;
  limitingSourceRateCcd(snr: number, exposure: number, skyRate: number, darkRate: number, readNoise: number, digitizationNoise: number, pixels: number, skyPixels: number): number;
}

export type Precision = Functions & {
  call(name: string, args: readonly number[]): number | LineFit;
};

export interface AstroObs {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** With no argument, loads astro-obs.wasm, the module file next to astro-obs.js in the package. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<AstroObs>;

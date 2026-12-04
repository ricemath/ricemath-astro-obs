import { AstroObsError, STATUS } from "../../wasm/js/astro-obs.js";
import type { AstroObs } from "../../wasm/js/astro-obs.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let currentEngine: AstroObs | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: AstroObs): void {
  currentEngine = value;
}

export function engine(): AstroObs {
  if (!currentEngine) throw new Error("Excel engine is not initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof AstroObsError)) throw error;
    const code =
      (error.status & 255) === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}

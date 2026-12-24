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

interface MeasuredLike {
  value: number;
  stdDev: number | null;
  warnings: readonly { kind: string; input: string }[];
  unavailable: { stdDev?: string };
}

/** A cell that shows an Excel error; the add-in's error factory decides its form. */
export function errorCell(code: ExcelErrorCode, message: string): unknown {
  return errorFactory(code, message);
}

/**
 * One row for a _U function: value, std_dev, note. An empty std_dev counts as 0. An unavailable
 * output has #N/A in the first two cells and the reason in the note cell. A refused call throws
 * the same error as the plain function (std_dev errors name std_dev).
 */
export function measuredRow(
  member: string,
  values: readonly number[],
  deviations: readonly (number | null | undefined)[],
): (number | string)[][] {
  return call(() => {
    const f64 = engine().f64 as unknown as Record<string, (...args: unknown[]) => MeasuredLike>;
    const method = f64[member];
    if (!method) throw new Error(`unknown function ${member}`);
    const args = values.map((value, i) => ({ value, stdDev: deviations[i] ?? 0 }));
    const warn = console.warn;
    console.warn = (): void => undefined; // the note cell carries the warning
    let result: MeasuredLike;
    try {
      result = method.apply(f64, args);
    } finally {
      console.warn = warn;
    }
    if (result.stdDev === null) {
      const reason = result.unavailable.stdDev ?? "unavailable";
      return [[errorCell("#N/A", reason), errorCell("#N/A", reason), reason]] as (
        number | string
      )[][];
    }
    const note = result.warnings
      .map(
        (w): string =>
          `near_limit: the 2 standard deviation interval of ${w.input} leaves its range`,
      )
      .join("; ");
    return [[result.value, result.stdDev, note]];
  });
}

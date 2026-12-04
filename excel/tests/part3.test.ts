import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/astro-obs.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const cases: [string, number[][]][] = [
  [
    "magnitude_per_pixel",
    [
      [20, 0.25],
      [-300, 2],
    ],
  ],
  [
    "count_rate",
    [
      [20, 25],
      [-2, 1],
    ],
  ],
  ["magnitude_total", [[-300, -290, 3], [0]]],
  [
    "surface_brightness",
    [
      [20, 0.25],
      [-300, 2],
    ],
  ],
  [
    "apparent_magnitude",
    [
      [5, 10],
      [-2, 1000],
    ],
  ],
  ["magnitude_error_from_snr", [[1], [1000]]],
  ["plate_scale", [[1000], [0.1]]],
  [
    "angular_size",
    [
      [0, 1000],
      [10, 1000],
    ],
  ],
  [
    "size_from_angle",
    [
      [0, 1000],
      [0.2, 1000],
    ],
  ],
  [
    "focal_plane_angle",
    [
      [-5, 1000],
      [0, 1000],
    ],
  ],
  [
    "focal_plane_offset",
    [
      [-0.2, 1000],
      [0, 1000],
    ],
  ],
  [
    "diffraction_limit",
    [
      [5e-7, 1],
      [1, 2],
    ],
  ],
  [
    "refraction_from_apparent",
    [
      [0, 1],
      [0.5, 1.0003],
    ],
  ],
  [
    "refraction_from_true",
    [
      [Math.PI / 2, 1.0003],
      [0.5, 1],
    ],
  ],
  [
    "differential_refraction",
    [
      [0.5, 1.0003, 1.0004],
      [0, 1, 1],
    ],
  ],
  [
    "refraction_tan_series",
    [
      [0.5, 0.0003, -0.0000003],
      [0, 1, 2],
    ],
  ],
  [
    "refraction_shell_from_apparent",
    [
      [Math.PI / 2, 1.0003, 758],
      [0, 1, 1],
    ],
  ],
  [
    "refraction_shell_from_true",
    [
      [Math.PI / 2, 1.0003, 758],
      [0.5, 1, 1],
    ],
  ],
  [
    "signal_to_noise",
    [
      [4, 0, 0, 0, 1, 1],
      [10, 2, 1, 3, 2.5, 60],
    ],
  ],
  [
    "exposure_time",
    [
      [2, 4, 0, 0, 0, 1],
      [5, 10, 2, 1, 3, 2.5],
    ],
  ],
  [
    "limiting_source_rate",
    [
      [2, 1, 0, 0, 0, 1],
      [5, 60, 2, 1, 3, 2.5],
    ],
  ],
  [
    "signal_to_noise_ccd",
    [
      [4, 0, 0, 0, 0, 1, 1, 1],
      [10, 2, 1, 3, 0.5, 2.5, 100, 60],
    ],
  ],
  [
    "exposure_time_ccd",
    [
      [2, 4, 0, 0, 0, 0, 1, 1],
      [5, 10, 2, 1, 3, 0.5, 2.5, 100],
    ],
  ],
  [
    "limiting_source_rate_ccd",
    [
      [2, 1, 0, 0, 0, 0, 1, 1],
      [5, 60, 2, 1, 3, 0.5, 2.5, 100],
    ],
  ],
];
const bound: Record<string, unknown> = functions;
await test("part 3 exposes all 24 functions before loading wasm", (): void => {
  assert.equal(cases.length, 24);
  for (const [name] of cases) assert.equal(typeof bound[name], "function", name);
});
const source = process.env.RICEMATH_ASTRO_OBS_WASM;
assert.ok(source, "RICEMATH_ASTRO_OBS_WASM must name the wasm module");
const wrapper = await load(await readFile(source));
setEngine(wrapper);
for (const [name, inputs] of cases) {
  await test(`${name}: two valid inputs preserve wrapper bits`, (): void => {
    for (const args of inputs) {
      const invoke = bound[name] as (...args: unknown[]) => number;
      const excelArgs = name === "magnitude_total" ? [[args.slice(0, 2), args.slice(2)]] : args;
      assert.equal(bits(invoke(...excelArgs)), bits(wrapper.f64.call(name, args) as number));
    }
  });
}
await test("each module maps invalid inputs to Excel #NUM!", (): void => {
  for (const [name, args, field] of [
    ["magnitude_per_pixel", [20, 0], "pixel_area"],
    ["plate_scale", [0], "focal_length"],
    ["refraction_from_true", [-1, 1], "true_zenith"],
    ["signal_to_noise", [-1, 0, 0, 0, 1, 1], "source_rate"],
    ["magnitude_total", [[]], "magnitudes"],
  ] as const) {
    const invoke = bound[name] as (...args: unknown[]) => number;
    assert.throws((): number => invoke(...args), new RegExp(`#NUM!.*${field}`));
  }
});

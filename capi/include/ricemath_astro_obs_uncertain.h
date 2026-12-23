/*
 * Optional C ABI of measured inputs and outputs with an uncertainty note.
 * Include this header in addition to the plain header; it includes the plain header, which
 * stays unchanged. Plain callers never need this header.
 *
 * Layouts (frozen). Measured input: value, then std_dev, same unit as value. Measured output:
 * value, std_dev, then the int32_t note. The _f32 types use float for value and std_dev.
 *   rm_measured          { double value; double std_dev; }                 16 bytes
 *   rm_measured_out      { double value; double std_dev; int32_t note; }   24 bytes
 *   rm_measured_f32      { float value; float std_dev; }                    8 bytes
 *   rm_measured_out_f32  { float value; float std_dev; int32_t note; }     12 bytes
 *
 * The types have shared guards, so a header of another library that defines the same types
 * with the same guards can be included in either order.
 *
 * Note: 0 means no report. Otherwise note is kind + 256 * (input position + 1), where kind 1
 * is near_limit and kind 2 is unavailable, and the input position is zero-based among the
 * measured inputs. The caller is responsible for inspecting note after each call: a status
 * code of 0 can come with a nonzero note. rm_astro_obs_note_text returns static text that
 * must not be freed.
 */
#ifndef RICEMATH_ASTRO_OBS_UNCERTAIN_H
#define RICEMATH_ASTRO_OBS_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_astroobs.h"
#ifdef __cplusplus
extern "C" {
#endif

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct rm_measured {
    double value;
    double std_dev;
} rm_measured;
#endif

#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct rm_measured_out {
    double value;
    double std_dev;
    int32_t note;
} rm_measured_out;
#endif

#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct rm_measured_f32 {
    float value;
    float std_dev;
} rm_measured_f32;
#endif

#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct rm_measured_out_f32 {
    float value;
    float std_dev;
    int32_t note;
} rm_measured_out_f32;
#endif

#define RM_ASTRO_OBS_NOTE_NONE INT32_C(0)
#define RM_ASTRO_OBS_NOTE_NEAR_LIMIT INT32_C(1)
#define RM_ASTRO_OBS_NOTE_UNAVAILABLE INT32_C(2)

/* Static text of the kind of a note: "no report", "near_limit", "unavailable" or "unknown". */
const char *rm_astro_obs_note_text(int32_t note);

#ifdef __cplusplus
}
#endif
#endif

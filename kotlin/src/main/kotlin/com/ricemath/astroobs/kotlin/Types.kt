// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.
package com.ricemath.astroobs.kotlin

/** A measured value and its standard deviation. */
typealias Measured = com.ricemath.astroobs.Measured

/** Result of a call with measured inputs: value, standard deviation, warnings. */
typealias MeasuredResult = com.ricemath.astroobs.MeasuredResult

/** The error of a call: kind, field, reason and the detail numbers. */
typealias AstroObsException = com.ricemath.astroobs.AstroObsException

/** The kind of an error. */
typealias ErrorKind = com.ricemath.astroobs.AstroObsException.Kind

/** Least-squares line in double precision: `slope` and `intercept`. */
typealias LineFit = com.ricemath.astroobs.AstroObs.LineFit

/** Least-squares line in single precision: `slope` and `intercept`. */
typealias LineFitF32 = com.ricemath.astroobs.AstroObs.LineFitF32

/** The settings of the library: keys with a value, a source and a name. */
typealias Settings = com.ricemath.astroobs.Settings

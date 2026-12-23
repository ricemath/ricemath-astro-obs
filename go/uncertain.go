package astroobs

import (
	"errors"
	"math"
	"strconv"
)

// Measured is a number with a standard deviation: one input of a U function.
type Measured[T Float] struct {
	value, stdDev T
}

// NewMeasured checks that stdDev is not negative, infinite or NaN. The value is checked by the function that receives it.
// BadStdDevError (with an empty Input) means stdDev is not valid.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

// ExactMeasured returns an exact number: its standard deviation is 0.
func ExactMeasured[T Float](value T) Measured[T] { return Measured[T]{value: value} }

// Value returns the nominal value.
func (m Measured[T]) Value() T { return m.value }

// StdDev returns the standard deviation.
func (m Measured[T]) StdDev() T { return m.stdDev }

// WarningKind names the kind of a Warning.
type WarningKind int

// WarningNearLimit means an input is within two standard deviations of a limit of its range.
const WarningNearLimit WarningKind = iota + 1

// Warning is a condition that does not stop a result.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: " and the input name.
func (w Warning) String() string { return "near_limit: " + w.Input }

// Uncertain is a result with its standard deviation and an optional warning (nil when none).
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// String returns "value +/- std_dev" and, with a warning, " (warning: near_limit: input)".
func (u Uncertain[T]) String() string {
	bits := 64
	if is32[T]() {
		bits = 32
	}
	s := strconv.FormatFloat(float64(u.Value), 'f', -1, bits) + " +/- " + strconv.FormatFloat(float64(u.StdDev), 'f', -1, bits)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is a result with the gradient: one partial derivative per input, also of an exact input.
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
}

// ErrBadStdDev identifies a negative, infinite or NaN standard deviation.
var ErrBadStdDev = errors.New("bad std_dev")

// ErrBadCorrelation identifies a correlation matrix that is not valid.
var ErrBadCorrelation = errors.New("bad correlation")

// ErrUnavailable identifies a result that has no finite standard deviation.
var ErrUnavailable = errors.New("unavailable")

// BadStdDevError names the input whose standard deviation is not valid (empty when not known).
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError gives the reason why a correlation matrix is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError gives the reason why no finite standard deviation exists.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// limit is the name and the closed range of one input.
type limit struct {
	name   string
	lo, hi float64
}

const correlationTol = 1e-12

// checkCorrelation checks a square, symmetric matrix with unit diagonal that is positive semidefinite (Cholesky with a tolerance).
func checkCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for _, row := range r {
		if len(row) != n {
			return bad("has the wrong size")
		}
	}
	for i := range n {
		if r[i][i] != 1 {
			return bad("has a diagonal other than 1")
		}
		for j := range i {
			x := r[i][j]
			if math.IsNaN(x) || math.IsInf(x, 0) || x != r[j][i] {
				return bad("is not symmetric")
			}
			if math.Abs(x) > 1+correlationTol {
				return bad("is not positive semidefinite")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := r[j][j]
		for k := range j {
			d -= l[j][k] * l[j][k]
		}
		if d < -correlationTol {
			return bad("is not positive semidefinite")
		}
		pivot := 0.0
		if d > correlationTol {
			pivot = math.Sqrt(d)
		}
		l[j][j] = pivot
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			if pivot > 0 {
				l[i][j] = s / pivot
			} else if math.Abs(s) > 1e-9 {
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

func finite64(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

// checkStdDev finds the first standard deviation that is negative, infinite or NaN and names its input.
func checkStdDev(limits []limit, stdDev []float64) error {
	for i, s := range stdDev {
		if !(finite64(s) && s >= 0) {
			name := ""
			if i < len(limits) {
				name = limits[i].name
			}
			return &BadStdDevError{Input: name}
		}
	}
	return nil
}

// usableGradient copies the gradient. With tolerant, a derivative that is not finite is set to 0 for an exact input
// and gives UnavailableError with the reason of its input otherwise.
func usableGradient(gradient, stdDev []float64, reasons []string, tolerant bool) ([]float64, error) {
	g := append([]float64(nil), gradient...)
	for i, d := range g {
		if tolerant && !finite64(d) && i < len(stdDev) && i < len(reasons) {
			if stdDev[i] > 0 {
				return nil, &UnavailableError{Reason: reasons[i]}
			}
			g[i] = 0
		}
		if !finite64(g[i]) {
			return nil, &UnavailableError{Reason: "a derivative is not finite"}
		}
	}
	return g, nil
}

// variance sums g[i] g[j] u[i] u[j] r[i][j] over all pairs; r is the identity when corr is nil.
func variance(g, stdDev []float64, corr [][]float64) float64 {
	sum := 0.0
	for i := range g {
		for j := range g {
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			sum += g[i] * g[j] * stdDev[i] * stdDev[j] * r
		}
	}
	return sum
}

// nearLimit returns a warning for the first input whose two-standard-deviation interval leaves its range.
func nearLimit(limits []limit, value, stdDev []float64) *Warning {
	for i, lim := range limits {
		if value[i]-2*stdDev[i] < lim.lo || value[i]+2*stdDev[i] > lim.hi {
			return &Warning{Kind: WarningNearLimit, Input: lim.name}
		}
	}
	return nil
}

// propagateCore is the shared end of every Propagate form: x is the plain result, gradient the partial derivatives.
// With tolerant, a derivative that is not finite is not used when its input is exact; reasons name the input otherwise.
func propagateCore(limits []limit, reasons []string, x float64, gradient, value, stdDev []float64, corr [][]float64, tolerant bool) (Propagated[float64], error) {
	n := len(limits)
	if len(gradient) != n || len(value) != n || len(stdDev) != n {
		return Propagated[float64]{}, &InvalidInputError{Name: "value", Reason: "the slices must have one element per input"}
	}
	if err := checkStdDev(limits, stdDev); err != nil {
		return Propagated[float64]{}, err
	}
	if corr != nil {
		if err := checkCorrelation(corr, n); err != nil {
			return Propagated[float64]{}, err
		}
	}
	g, err := usableGradient(gradient, stdDev, reasons, tolerant)
	if err != nil {
		return Propagated[float64]{}, err
	}
	sd := math.Sqrt(math.Max(variance(g, stdDev, corr), 0))
	if !finite64(sd) {
		return Propagated[float64]{}, &UnavailableError{Reason: "the standard deviation is not finite"}
	}
	out := Uncertain[float64]{Value: x, StdDev: sd, Warning: nearLimit(limits, value, stdDev)}
	return Propagated[float64]{Output: out, Gradient: g}, nil
}

// narrowUncertain keeps the plain result x and rounds the float64 standard deviation once to T.
func narrowUncertain[T Float](x T, p Uncertain[float64]) (Uncertain[T], error) {
	sd := T(p.StdDev)
	if !isFinite(sd) {
		return Uncertain[T]{}, &UnavailableError{Reason: "the standard deviation is not finite in f32"}
	}
	return Uncertain[T]{Value: x, StdDev: sd, Warning: p.Warning}, nil
}

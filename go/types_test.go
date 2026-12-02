package astroobs

import "testing"

func TestLineFitPlainData(t *testing.T) {
	f := LineFit[float64]{Slope: 0.15, Intercept: 10}
	copy := f
	if f != copy {
		t.Fatal("copy differs")
	}
	g := LineFit[float32]{Slope: 0.15, Intercept: 10}
	if g.Slope == g.Intercept {
		t.Fatal("fields differ")
	}
}

package astroobs

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float permits the floating-point types supported by the astronomy functions.
type Float interface {
	~float32 | ~float64
}

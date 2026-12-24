//! Reads the file `ricemath.yml` (or the path in the first argument) with the standard library,
//! applies its section `astroobs`, applies the environment, and prints the settings.
//!
//! The core crate has no file access and does not read the environment: this example does both
//! and gives the text to `apply_yaml` and `apply_env_var`.
//!
//! Run: `cargo run --example settings_file -- ricemath.yml`

use std::io::Write;

use ricemath_astro_obs::settings::Settings;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "ricemath.yml".to_owned());
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let n = settings
                .apply_yaml(&text)
                .map_err(|e| format!("{path}: {e}"))?;
            writeln!(std::io::stdout(), "{path}: {n} lines applied")?;
        }
        Err(e) => writeln!(std::io::stdout(), "{path}: not read ({e}); defaults")?,
    }
    for (name, value) in std::env::vars() {
        settings
            .apply_env_var(&name, &value)
            .map_err(|e| format!("{name}: {e}"))?;
    }
    writeln!(std::io::stdout(), "{}", settings.yaml())?;
    writeln!(
        std::io::stdout(),
        "fingerprint: {:016x}",
        settings.fingerprint()
    )?;
    Ok(())
}

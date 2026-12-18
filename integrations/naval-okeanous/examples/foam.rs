//! Delegates discovery and launching to Okeanous. No solver is bundled.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::io::Result<()> {
    use okeanous::openfoam::*;
    let installation = discover();
    println!("{installation:?}");
    if let Some(path) = std::env::args_os().nth(1) {
        let case = std::path::PathBuf::from(path).canonicalize()?;
        let solver = installation
            .inter_foam
            .ok_or_else(|| std::io::Error::other("interFoam unavailable"))?;
        if !case.join("system/controlDict").is_file() {
            return Err(std::io::Error::other("missing controlDict"));
        }
        let log = case.join("log.naval-interFoam");
        if log.exists() {
            return Err(std::io::Error::other("existing log"));
        }
        let status = launch(&solver, &case, &log)?.wait()?;
        if !status.success() {
            return Err(std::io::Error::other(format!(
                "solver exited with {status}"
            )));
        }
    }
    Ok(())
}
#[cfg(target_arch = "wasm32")]
fn main() {}

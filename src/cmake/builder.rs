// This handles CMake configuration, compilation and cleaning.
// We'll pass --config Debug or --config Release to support multi-configuration generators such as Visual Studio, as well as single-configuration generators.
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn build(path: &Path, release: bool) -> Result<()> {
    let root = path
        .canonicalize()
        .with_context(|| format!("Could not find project: {}", path.display()))?;

    if !root.join("CMakeLists.txt").is_file() {
        bail!("No CMakeLists.txt found in {}", root.display());
    }

    let build_dir = root.join("build");

    println!("Configuring CMake project...");

    let configure = Command::new("cmake")
        .arg("-S")
        .arg(&root)
        .arg("-B")
        .arg(&build_dir)
        .status()
        .context("Could not execute CMake. Is it installed and in PATH?")?;

    if !configure.success() {
        bail!("CMake configuration failed.");
    }

    let configuration = if release { "Release" } else { "Debug" };

    println!("Building {} configuration...", configuration);

    let status = Command::new("cmake")
        .arg("--build")
        .arg(&build_dir)
        .arg("--config")
        .arg(configuration)
        .status()
        .context("Failed to execute CMake build.")?;

    if !status.success() {
        bail!("Project build failed.");
    }

    println!("Build completed successfully!");

    Ok(())
}

pub fn clean(path: &Path) -> Result<()> {
    let root = path
        .canonicalize()
        .with_context(|| format!("Could not find project: {}", path.display()))?;

    if !root.join("CMakeLists.txt").is_file() {
        bail!("No CMakeLists.txt found in {}", root.display());
    }

    let build_dir = root.join("build");

    if !build_dir.exists() {
        println!("Nothing to clean.");
        return Ok(());
    }

    if !build_dir.is_dir() {
        bail!("Build path exists but is not a directory.");
    }

    fs::remove_dir_all(&build_dir).context("Failed to remove build directory.")?;

    println!("Build directory removed.");

    Ok(())
}

use anyhow::{Context, Result};
use flate2::write::GzEncoder;
use flate2::Compression;
use std::env;
use std::fs;
use std::io::prelude::*;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn compress(binary: Vec<u8>) -> Result<Vec<u8>> {
  let mut writer = GzEncoder::new(Vec::<u8>::with_capacity(binary.len()), Compression::best());
  writer.write_all(&binary)?;
  Ok(writer.finish()?)
}

fn build_alkane(wasm_target_dir: &str, features: &[&'static str]) -> Result<()> {
  let mut cmd = Command::new("cargo");
  cmd.env("CARGO_TARGET_DIR", wasm_target_dir)
    .arg("build")
    .arg("--release")
    .arg("--target")
    .arg("wasm32-unknown-unknown")
    .stdout(Stdio::inherit())
    .stderr(Stdio::inherit());

  if !features.is_empty() {
    cmd.arg("--features").arg(features.join(","));
  }

  let status = cmd.spawn()?.wait()?;
  anyhow::ensure!(status.success(), "cargo build failed");
  Ok(())
}

fn main() -> Result<()> {
  if std::env::var("BUILD_IN_PROGRESS").is_ok() {
    println!("Build script already running, skipping to prevent recursion");
    return Ok(());
  }
  std::env::set_var("BUILD_IN_PROGRESS", "1");

  let env_var = env::var_os("OUT_DIR").context("OUT_DIR not set")?;
  let base_dir = Path::new(&env_var)
    .parent().and_then(Path::parent) // deps
    .and_then(Path::parent)          // build profile dir
    .and_then(Path::parent)          // target/{profile}
    .context("could not derive base_dir from OUT_DIR")?;

  let out_dir = base_dir.join("release");
  let wasm_dir = base_dir.parent().context("no parent for base_dir")?.join("alkanes");
  fs::create_dir_all(&wasm_dir).context("create alkanes target dir")?;

  let wasm_str = wasm_dir.to_str().context("non-utf8 path")?;
  let crates_dir = out_dir
    .parent().and_then(Path::parent).and_then(Path::parent)
    .context("could not derive crates_dir")?;
  std::env::set_current_dir(&crates_dir).context("chdir crates_dir")?;

  // build wasm
  build_alkane(wasm_str, &[])?;

  let mod_name = "ocbtw_child";
  let wasm_path: PathBuf = Path::new(wasm_str)
    .join("wasm32-unknown-unknown")
    .join("release")
    .join(format!("{mod_name}.wasm"));

  anyhow::ensure!(wasm_path.exists(), "expected wasm at {}", wasm_path.display());

  let bytes = fs::read(&wasm_path)
    .with_context(|| format!("read {}", wasm_path.display()))?;
  let compressed = compress(bytes)?;

  let gz_path = wasm_path.with_extension("wasm.gz");
  if let Some(parent) = gz_path.parent() {
    fs::create_dir_all(parent).ok();
  }
  fs::write(&gz_path, &compressed)
    .with_context(|| format!("write {}", gz_path.display()))?;

  Ok(())
}

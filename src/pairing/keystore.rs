// long-term keypair persistence

use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

pub fn config_dir() -> Result<PathBuf> {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .context("no $HOME or $XDG_CONFIG_HOME")?;
    let p = base.join("kith");
    fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn load_or_create() -> Result<(Vec<u8>, Vec<u8>)> {
    let dir = config_dir()?;
    let priv_path = dir.join("static.priv");
    let pub_path = dir.join("static.pub");
    if priv_path.exists() && pub_path.exists() {
        Ok((fs::read(&priv_path)?, fs::read(&pub_path)?))
    } else {
        let (priv_key, pub_key) = kith_core::pairing::generate_keypair()?;
        fs::write(&priv_path, &priv_key)?;
        fs::write(&pub_path, &pub_key)?;
        Ok((priv_key, pub_key))
    }
}

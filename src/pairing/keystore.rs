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
        let priv_key = fs::read(&priv_path)?;
        let pub_key = fs::read(&pub_path)?;
        Ok((priv_key, pub_key))
    } else {
        let kp = snow::Builder::new(super::handshake::params()).generate_keypair()?;
        fs::write(&priv_path, &kp.private)?;
        fs::write(&pub_path, &kp.public)?;
        Ok((kp.private, kp.public))
    }
}

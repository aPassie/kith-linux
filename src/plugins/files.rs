// file transfer plugin stub

use anyhow::Result;
use std::path::Path;
use tokio::fs;

pub async fn send_file(_path: &Path) -> Result<()> {
    Ok(())
}

pub async fn receive_file(dest: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(dest, bytes).await?;
    Ok(())
}

// clipboard sync glue

use crate::plugins::clipboard;
use crate::session::{Side, run};
use anyhow::Result;
use iroh::endpoint::Connection;
use kith_core::proto::{ClipboardEntry, Frame};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, mpsc};

pub async fn handle(conn: Connection, side: Side) -> Result<()> {
    let (out_tx, out_rx) = mpsc::channel::<Frame>(32);
    let (in_tx, mut in_rx) = mpsc::channel::<Frame>(32);

    let last: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    let watcher_last = last.clone();
    let watcher_tx = out_tx.clone();
    let watcher = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(500)).await;
            let text = match clipboard::read_text() {
                Ok(Some(t)) => t,
                _ => continue,
            };
            let mut guard = watcher_last.lock().await;
            if guard.as_deref() == Some(text.as_str()) {
                continue;
            }
            *guard = Some(text.clone());
            drop(guard);
            let frame = Frame::Clipboard(ClipboardEntry {
                text,
                at_unix_ms: now_ms(),
            });
            if watcher_tx.send(frame).await.is_err() {
                break;
            }
        }
    });

    let applier_last = last.clone();
    let applier = tokio::spawn(async move {
        while let Some(frame) = in_rx.recv().await {
            if let Frame::Clipboard(entry) = frame {
                *applier_last.lock().await = Some(entry.text.clone());
                if let Err(e) = clipboard::write_text(&entry.text) {
                    eprintln!("clipboard write failed: {e}");
                }
            }
        }
    });

    let result = run(conn, side, out_rx, in_tx).await;
    watcher.abort();
    applier.abort();
    result
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

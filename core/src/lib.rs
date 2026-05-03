// kith shared core

pub mod pairing;
pub mod proto;

use proto::{ClipboardEntry, Frame};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

pub const ALPN: &[u8] = b"kith/1";

#[derive(Debug, thiserror::Error)]
pub enum KithError {
    #[error("invalid peer id")]
    InvalidPeerId,
    #[error("network error")]
    NetworkError,
    #[error("not initialized")]
    NotInitialized,
    #[error("already initialized")]
    AlreadyInitialized,
}

struct State {
    _rt: Arc<Runtime>,
    our_id: String,
    outbox_tx: mpsc::Sender<Frame>,
    inbox: Arc<Mutex<VecDeque<String>>>,
}

static STATE: OnceLock<State> = OnceLock::new();

pub fn init(peer_id_hex: String) -> Result<(), KithError> {
    if STATE.get().is_some() {
        return Err(KithError::AlreadyInitialized);
    }

    let rt = Arc::new(Runtime::new().map_err(|_| KithError::NetworkError)?);
    let inbox: Arc<Mutex<VecDeque<String>>> = Arc::new(Mutex::new(VecDeque::new()));
    let inbox_for_task = inbox.clone();

    let peer_id: iroh::EndpointId = peer_id_hex.parse().map_err(|_| KithError::InvalidPeerId)?;

    let (outbox_tx, mut outbox_rx) = mpsc::channel::<Frame>(32);

    let our_id = rt.block_on(async {
        let endpoint = iroh::Endpoint::builder(iroh::endpoint::presets::N0)
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await
            .map_err(|_| KithError::NetworkError)?;
        let our_id = endpoint.id().to_string();
        let endpoint_for_task = endpoint.clone();
        tokio::spawn(async move {
            let conn = match endpoint_for_task.connect(peer_id, ALPN).await {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("dial failed: {e}");
                    return;
                }
            };
            let (mut send, mut recv) = match conn.open_bi().await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("open_bi: {e}");
                    return;
                }
            };
            tokio::spawn(async move {
                loop {
                    let mut len_buf = [0u8; 4];
                    if recv.read_exact(&mut len_buf).await.is_err() {
                        break;
                    }
                    let len = u32::from_le_bytes(len_buf) as usize;
                    if len > 16 * 1024 * 1024 {
                        break;
                    }
                    let mut buf = vec![0u8; len];
                    if recv.read_exact(&mut buf).await.is_err() {
                        break;
                    }
                    if let Ok(Frame::Clipboard(entry)) = proto::decode(&buf) {
                        if let Ok(mut q) = inbox_for_task.lock() {
                            q.push_back(entry.text);
                            while q.len() > 2 {
                                q.pop_front();
                            }
                        }
                    }
                }
            });
            tokio::spawn(async move {
                while let Some(frame) = outbox_rx.recv().await {
                    let bytes = proto::encode(&frame);
                    let len = (bytes.len() as u32).to_le_bytes();
                    if send.write_all(&len).await.is_err() {
                        break;
                    }
                    if send.write_all(&bytes).await.is_err() {
                        break;
                    }
                }
            });
        });
        Ok::<String, KithError>(our_id)
    })?;

    let state = State {
        _rt: rt,
        our_id,
        outbox_tx,
        inbox,
    };
    STATE.set(state).map_err(|_| KithError::AlreadyInitialized)?;
    Ok(())
}

pub fn push_clipboard(text: String) -> Result<(), KithError> {
    let state = STATE.get().ok_or(KithError::NotInitialized)?;
    let frame = Frame::Clipboard(ClipboardEntry {
        text,
        at_unix_ms: now_ms(),
    });
    state
        .outbox_tx
        .try_send(frame)
        .map_err(|_| KithError::NetworkError)
}

pub fn pop_clipboard() -> Option<String> {
    STATE.get()?.inbox.lock().ok()?.pop_front()
}

pub fn our_id() -> String {
    STATE
        .get()
        .map(|s| s.our_id.clone())
        .unwrap_or_default()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

uniffi::include_scaffolding!("kith");

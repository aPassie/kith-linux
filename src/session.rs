// frame i/o over an iroh bidi stream

use anyhow::{Result, anyhow};
use iroh::endpoint::{Connection, RecvStream, SendStream};
use kith_core::proto::{Frame, decode, encode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

pub enum Side {
    Initiator,
    Responder,
}

const MAX_FRAME: usize = 16 * 1024 * 1024;

async fn write_frame(send: &mut SendStream, frame: &Frame) -> Result<()> {
    let bytes = encode(frame);
    let len = (bytes.len() as u32).to_le_bytes();
    send.write_all(&len).await?;
    send.write_all(&bytes).await?;
    Ok(())
}

async fn read_frame(recv: &mut RecvStream) -> Result<Option<Frame>> {
    let mut len_buf = [0u8; 4];
    if recv.read_exact(&mut len_buf).await.is_err() {
        return Ok(None);
    }
    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME {
        return Err(anyhow!("frame too large: {len}"));
    }
    let mut buf = vec![0u8; len];
    recv.read_exact(&mut buf).await?;
    Ok(Some(decode(&buf)?))
}

pub async fn run(
    conn: Connection,
    side: Side,
    mut outbox: mpsc::Receiver<Frame>,
    inbox: mpsc::Sender<Frame>,
) -> Result<()> {
    let (mut send, mut recv) = match side {
        Side::Initiator => conn.open_bi().await?,
        Side::Responder => conn.accept_bi().await?,
    };

    let reader = tokio::spawn(async move {
        loop {
            match read_frame(&mut recv).await {
                Ok(Some(frame)) => {
                    if inbox.send(frame).await.is_err() {
                        break;
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    eprintln!("frame read error: {e}");
                    break;
                }
            }
        }
    });

    let writer = tokio::spawn(async move {
        while let Some(frame) = outbox.recv().await {
            if let Err(e) = write_frame(&mut send, &frame).await {
                eprintln!("frame write error: {e}");
                break;
            }
        }
    });

    let _ = tokio::join!(reader, writer);
    Ok(())
}

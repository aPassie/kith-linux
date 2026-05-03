// wire-format frames

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Frame {
    Hello(Hello),
    Clipboard(ClipboardEntry),
    Battery(BatteryStatus),
    Notification(Notification),
    NotificationDismissed { key: String },
    CallRinging(CallInfo),
    CallMute,
    FileBegin(FileBegin),
    FileChunk(FileChunk),
    FileEnd { id: u64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hello {
    pub device_name: String,
    pub proto_version: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub text: String,
    pub at_unix_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryStatus {
    pub level: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub key: String,
    pub app_id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub at_unix_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallInfo {
    pub caller: Option<String>,
    pub number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileBegin {
    pub id: u64,
    pub name: String,
    pub size: u64,
    pub blake3: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChunk {
    pub id: u64,
    pub offset: u64,
    pub data: Vec<u8>,
}

pub const PROTO_VERSION: u16 = 1;

pub fn encode(frame: &Frame) -> Vec<u8> {
    postcard::to_allocvec(frame).expect("postcard encode")
}

pub fn decode(bytes: &[u8]) -> Result<Frame, postcard::Error> {
    postcard::from_bytes(bytes)
}

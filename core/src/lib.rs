// kith shared core

pub mod pairing;
pub mod proto;

pub const ALPN: &[u8] = b"kith/1";

pub fn greet(name: String) -> String {
    format!("hello {}", name)
}

uniffi::include_scaffolding!("kith");

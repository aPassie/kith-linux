// kith shared core

pub mod pairing;
pub mod proto;

pub fn greet(name: String) -> String {
    format!("hello {}", name)
}

uniffi::include_scaffolding!("kith");

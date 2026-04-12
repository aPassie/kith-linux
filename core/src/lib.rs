// kith shared core

pub fn greet(name: String) -> String {
    format!("hello {}", name)
}

uniffi::include_scaffolding!("kith");

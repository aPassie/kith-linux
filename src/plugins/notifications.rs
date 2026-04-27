// freedesktop notifications plugin

use anyhow::Result;
use std::collections::HashMap;
use zbus::Connection;
use zbus::zvariant::Value;

pub async fn send(conn: &Connection, summary: &str, body: &str) -> Result<u32> {
    let proxy = zbus::Proxy::new(
        conn,
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
    )
    .await?;

    let actions: Vec<&str> = vec![];
    let hints: HashMap<&str, Value> = HashMap::new();

    let id: u32 = proxy
        .call(
            "Notify",
            &("kith", 0u32, "", summary, body, actions, hints, -1i32),
        )
        .await?;
    Ok(id)
}

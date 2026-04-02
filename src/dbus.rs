// dbus session connection

use anyhow::Result;
use zbus::Connection;

pub async fn session() -> Result<Connection> {
    let conn = Connection::session().await?;
    Ok(conn)
}

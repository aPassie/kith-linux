// iroh transport

use anyhow::Result;
use iroh::endpoint::presets::N0;
use iroh::{Endpoint, EndpointId};
use kith_core::ALPN;

pub struct Transport {
    pub endpoint: Endpoint,
}

impl Transport {
    pub async fn start() -> Result<Self> {
        let endpoint = Endpoint::builder(N0)
            .alpns(vec![ALPN.to_vec()])
            .bind()
            .await?;
        Ok(Self { endpoint })
    }

    pub fn id(&self) -> EndpointId {
        self.endpoint.id()
    }

    pub async fn dial(&self, peer: EndpointId) -> Result<iroh::endpoint::Connection> {
        Ok(self.endpoint.connect(peer, ALPN).await?)
    }

    pub async fn accept_loop(&self) -> Result<()> {
        loop {
            let Some(incoming) = self.endpoint.accept().await else {
                break;
            };
            tokio::spawn(async move {
                match incoming.await {
                    Ok(conn) => {
                        println!("connected from {:?}", conn.remote_id());
                        if let Err(e) =
                            crate::clipboard_sync::handle(conn, crate::session::Side::Responder)
                                .await
                        {
                            eprintln!("session ended: {e}");
                        }
                    }
                    Err(e) => eprintln!("connection error: {e}"),
                }
            });
        }
        Ok(())
    }
}

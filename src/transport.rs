// iroh transport

use anyhow::Result;
use iroh::endpoint::presets::N0;
use iroh::{Endpoint, EndpointId};

pub struct Transport {
    pub endpoint: Endpoint,
}

impl Transport {
    pub async fn start() -> Result<Self> {
        let endpoint = Endpoint::builder(N0).bind().await?;
        Ok(Self { endpoint })
    }

    pub fn id(&self) -> EndpointId {
        self.endpoint.id()
    }
}

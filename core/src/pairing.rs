// noise xx pairing driver

use anyhow::{Result, anyhow};
use snow::{Builder, HandshakeState, TransportState, params::NoiseParams};

pub fn params() -> NoiseParams {
    "Noise_XX_25519_ChaChaPoly_BLAKE2s".parse().unwrap()
}

pub fn generate_keypair() -> Result<(Vec<u8>, Vec<u8>)> {
    let kp = Builder::new(params()).generate_keypair()?;
    Ok((kp.private, kp.public))
}

pub struct Initiator {
    state: HandshakeState,
}

impl Initiator {
    pub fn new(static_secret: &[u8]) -> Result<Self> {
        let state = Builder::new(params())
            .local_private_key(static_secret)?
            .build_initiator()?;
        Ok(Self { state })
    }

    pub fn write_msg1(&mut self) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; 256];
        let n = self.state.write_message(&[], &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn read_msg2(&mut self, msg2: &[u8]) -> Result<()> {
        let mut payload = vec![0u8; 1024];
        self.state.read_message(msg2, &mut payload)?;
        Ok(())
    }

    pub fn write_msg3(&mut self) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; 256];
        let n = self.state.write_message(&[], &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn handshake_hash(&self) -> Vec<u8> {
        self.state.get_handshake_hash().to_vec()
    }

    pub fn remote_static(&self) -> Option<Vec<u8>> {
        self.state.get_remote_static().map(|b| b.to_vec())
    }

    pub fn into_transport(self) -> Result<TransportState> {
        self.state
            .into_transport_mode()
            .map_err(|e| anyhow!("transport mode: {e}"))
    }
}

pub struct Responder {
    state: HandshakeState,
}

impl Responder {
    pub fn new(static_secret: &[u8]) -> Result<Self> {
        let state = Builder::new(params())
            .local_private_key(static_secret)?
            .build_responder()?;
        Ok(Self { state })
    }

    pub fn read_msg1(&mut self, msg1: &[u8]) -> Result<()> {
        let mut payload = vec![0u8; 1024];
        self.state.read_message(msg1, &mut payload)?;
        Ok(())
    }

    pub fn write_msg2(&mut self) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; 256];
        let n = self.state.write_message(&[], &mut buf)?;
        buf.truncate(n);
        Ok(buf)
    }

    pub fn read_msg3(&mut self, msg3: &[u8]) -> Result<()> {
        let mut payload = vec![0u8; 1024];
        self.state.read_message(msg3, &mut payload)?;
        Ok(())
    }

    pub fn handshake_hash(&self) -> Vec<u8> {
        self.state.get_handshake_hash().to_vec()
    }

    pub fn remote_static(&self) -> Option<Vec<u8>> {
        self.state.get_remote_static().map(|b| b.to_vec())
    }

    pub fn into_transport(self) -> Result<TransportState> {
        self.state
            .into_transport_mode()
            .map_err(|e| anyhow!("transport mode: {e}"))
    }
}

pub fn derive_sas(handshake_hash: &[u8]) -> String {
    let mut out = String::with_capacity(14);
    for (i, b) in handshake_hash.iter().take(6).enumerate() {
        if i > 0 && i % 2 == 0 {
            out.push('-');
        }
        out.push_str(&format!("{:02x}", b));
    }
    out
}

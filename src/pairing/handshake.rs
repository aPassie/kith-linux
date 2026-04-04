// noise xx handshake

use anyhow::Result;
use snow::{Builder, HandshakeState, params::NoiseParams};

pub fn params() -> NoiseParams {
    "Noise_XX_25519_ChaChaPoly_BLAKE2s".parse().unwrap()
}

pub fn initiator(static_secret: &[u8]) -> Result<HandshakeState> {
    let state = Builder::new(params())
        .local_private_key(static_secret)?
        .build_initiator()?;
    Ok(state)
}

pub fn responder(static_secret: &[u8]) -> Result<HandshakeState> {
    let state = Builder::new(params())
        .local_private_key(static_secret)?
        .build_responder()?;
    Ok(state)
}

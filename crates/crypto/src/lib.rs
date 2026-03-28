use aes::Aes128;
use anyhow::{anyhow, Result};
use cbc::Decryptor;
use cipher::{BlockDecryptMut, KeyIvInit};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand_core::OsRng;
use sha2::Sha512;
use srp::groups::G_3072;
use srp::server::{SrpServer, SrpServerGroup};
use std::collections::HashMap;
use tracing::debug;

pub struct AirPlayCrypto;

pub struct HandshakeState {
    pub srp_server: Option<SrpServer<'static, Sha512>>,
    pub session_key: Option<[u8; 32]>,
}

impl AirPlayCrypto {
    pub fn decrypt_aes_cbc(key: &[u8], iv: &[u8], data: &[u8]) -> Result<Vec<u8>> {
        if key.len() != 16 || iv.len() != 16 {
            return Err(anyhow!("Invalid key or IV length"));
        }

        let mut buf = data.to_vec();
        let decryptor = Decryptor::<Aes128>::new(key.into(), iv.into());
        decryptor.decrypt_blocks_mut_slice(&mut buf);
        Ok(buf)
    }

    pub fn decrypt_stream_packet(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
        if data.len() < 16 {
            return Err(anyhow!("Packet too short for IV"));
        }
        let iv = &data[0..16];
        let encrypted_payload = &data[16..];
        Self::decrypt_aes_cbc(key, iv, encrypted_payload)
    }

    // Pair-Setup Phase: SRP Initialization
    pub fn init_srp_setup(username: &str, password: &str) -> Result<(Vec<u8>, SrpServer<'static, Sha512>)> {
        // This is a simplified SRP exchange boilerplate
        // In a real device, the salt and verifier would be pre-generated
        let salt = b"salt"; 
        let verifier = b"verifier"; // Pre-calculated for SRP
        
        // SrpServer calculation usually happens here
        // Placeholder for the actual SRP server initialization
        Err(anyhow!("SRP setup implementation requires pre-generated verifiers"))
    }

    // Ed25519 Signing for Pair-Verify
    pub fn sign_handshake(data: &[u8], signing_key: &SigningKey) -> Signature {
        signing_key.sign(data)
    }

    pub fn verify_signature(data: &[u8], signature: &[u8], public_key: &[u8]) -> Result<()> {
        let sig = Signature::from_slice(signature).map_err(|_| anyhow!("Invalid signature format"))?;
        let pub_key = VerifyingKey::from_bytes(public_key.try_into()?)
            .map_err(|_| anyhow!("Invalid public key format"))?;
        
        pub_key.verify_strict(data, &sig)
            .map_err(|_| anyhow!("Signature verification failed"))
    }
}

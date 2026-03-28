use anyhow::{anyhow, Result};
use plist::Value;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct AirPlayProtocol;

#[derive(Debug, Clone, PartialEq)]
pub enum TlvType {
    Method = 0x01,
    Identifier = 0x02,
    Salt = 0x03,
    PublicKey = 0x04,
    Proof = 0x05,
    EncryptedData = 0x06,
    Sequence = 0x07,
    Error = 0x08,
    Backoff = 0x09,
    Signature = 0x0A,
}

#[derive(Debug)]
pub struct Tlv {
    pub tag: u8,
    pub length: usize,
    pub value: Vec<u8>,
}

impl AirPlayProtocol {
    pub fn parse_tlv_list(data: &[u8]) -> Result<Vec<Tlv>> {
        let mut tlvs = Vec::new();
        let mut pos = 0;
        
        while pos + 2 <= data.len() {
            let tag = data[pos];
            let length = data[pos + 1] as usize;
            pos += 2;
            
            if pos + length > data.len() {
                return Err(anyhow!("Invalid TLV length at pos {}", pos));
            }
            
            let value = data[pos..pos + length].to_vec();
            tlvs.push(Tlv { tag, length, value });
            pos += length;
        }
        
        Ok(tlvs)
    }

    pub fn encode_tlv(tag: u8, value: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.push(tag);
        encoded.push(value.len() as u8);
        encoded.extend_from_slice(value);
        encoded
    }

    pub fn parse_plist(data: &[u8]) -> Result<Value> {
        let cursor = std::io::Cursor::new(data);
        let value = Value::from_reader(cursor)?;
        Ok(value)
    }

    pub fn build_plist(value: &Value) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        plist::to_writer_binary(&mut buf, value)?;
        Ok(buf)
    }
}

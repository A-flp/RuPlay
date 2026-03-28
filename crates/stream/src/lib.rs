use anyhow::{anyhow, Result};
use byteorder::{BigEndian, ReadBytesExt};
use std::io::Cursor;
use tracing::{debug, error, info};

pub struct RtpPacket {
    pub version: u8,
    pub payload_type: u8,
    pub sequence_number: u16,
    pub timestamp: u32,
    pub ssrc: u32,
    pub payload: Vec<u8>,
}

pub struct StreamProcessor {
    buffer: Vec<u8>,
    last_seq: u16,
    expecting_more: bool,
}

impl StreamProcessor {
    pub fn new() -> Self {
        Self {
            buffer: Vec::new(),
            last_seq: 0,
            expecting_more: false,
        }
    }

    pub fn parse_rtp(data: &[u8]) -> Result<RtpPacket> {
        let mut cursor = Cursor::new(data);
        let b1 = cursor.read_u8()?;
        let b2 = cursor.read_u8()?;
        
        let version = (b1 >> 6) & 0x03;
        let payload_type = b2 & 0x7F;
        let sequence_number = cursor.read_u16::<BigEndian>()?;
        let timestamp = cursor.read_u32::<BigEndian>()?;
        let ssrc = cursor.read_u32::<BigEndian>()?;
        
        // Skip extension if present
        if (b1 >> 4) & 0x01 == 1 {
            let _ext_id = cursor.read_u16::<BigEndian>()?;
            let ext_len = cursor.read_u16::<BigEndian>()? as usize;
            cursor.set_position(cursor.position() + (ext_len * 4) as u64);
        }
        
        let payload_offset = cursor.position() as usize;
        let payload = data[payload_offset..].to_vec();
        
        Ok(RtpPacket {
            version,
            payload_type,
            sequence_number,
            timestamp,
            ssrc,
            payload,
        })
    }

    // Modern H.264 FU-A Depacketization
    pub fn process_packet(&mut self, packet: RtpPacket) -> Result<Option<Vec<u8>>> {
        let payload = packet.payload;
        if payload.is_empty() {
            return Ok(None);
        }

        let fu_indicator = payload[0];
        let fu_header = payload[1];
        
        let nalu_type = fu_indicator & 0x1F;
        
        if nalu_type == 28 { // FU-A
            let start_bit = (fu_header >> 7) & 0x01;
            let end_bit = (fu_header >> 6) & 0x01;
            let actual_type = fu_header & 0x1F;
            
            if start_bit == 1 {
                // New NAL unit starting
                self.buffer.clear();
                // Annex-B start code
                self.buffer.extend_from_slice(&[0, 0, 0, 1]);
                // Reconstruct NAL header
                let nalu_header = (fu_indicator & 0xE0) | actual_type;
                self.buffer.push(nalu_header);
                self.buffer.extend_from_slice(&payload[2..]);
                self.expecting_more = true;
            } else if self.expecting_more {
                self.buffer.extend_from_slice(&payload[2..]);
                if end_bit == 1 {
                    self.expecting_more = false;
                    return Ok(Some(self.buffer.clone()));
                }
            }
        } else {
            // Single NAL unit packet
            let mut nalu = Vec::new();
            nalu.extend_from_slice(&[0, 0, 0, 1]);
            nalu.extend_from_slice(&payload);
            self.expecting_more = false;
            return Ok(Some(nalu));
        }

        Ok(None)
    }
}

use anyhow::{anyhow, Result};
use ffmpeg_next as ffmpeg;
use ffmpeg::codec::{decoder, Context, Packet};
use ffmpeg::util::frame::Audio;
use tracing::{debug, info};

pub struct AudioDecoder {
    decoder: decoder::Audio,
}

impl AudioDecoder {
    pub fn new() -> Result<Self> {
        ffmpeg::init()?;
        
        let codec = ffmpeg::decoder::find(ffmpeg::codec::Id::AAC)
            .ok_or_else(|| anyhow!("Codec AAC not found"))?;
            
        let mut context = Context::new();
        let decoder = context.decoder().audio(codec)?;
        
        Ok(Self { decoder })
    }

    pub fn decode(&mut self, data: &[u8]) -> Result<Vec<Audio>> {
        let packet = Packet::copy(data);
        self.decoder.send_packet(&packet)?;
        
        let mut frames = Vec::new();
        let mut frame = Audio::empty();
        
        while self.decoder.receive_frame(&mut frame).is_ok() {
            frames.push(frame.clone());
        }
        
        Ok(frames)
    }
}

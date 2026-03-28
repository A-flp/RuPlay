use anyhow::{anyhow, Result};
use ffmpeg_next as ffmpeg;
use ffmpeg::codec::{decoder, Context, Packet};
use ffmpeg::format::Pixel;
use ffmpeg::software::scaling::{context::Context as ScalerContext, flag::Flags};
use ffmpeg::util::frame::Video;
use tracing::{debug, info};

pub struct H264Decoder {
    decoder: decoder::Video,
    scaler: ScalerContext,
    width: u32,
    height: u32,
}

impl H264Decoder {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        ffmpeg::init()?;
        
        let codec = ffmpeg::decoder::find(ffmpeg::codec::Id::H264)
            .ok_or_else(|| anyhow!("Codec H264 not found"))?;
            
        let mut context = Context::new();
        let decoder = context.decoder().video(codec)?;
        
        let scaler = ScalerContext::get(
            decoder.format(),
            decoder.width(),
            decoder.height(),
            Pixel::RGBA,
            width,
            height,
            Flags::BILINEAR,
        )?;
        
        Ok(Self {
            decoder,
            scaler,
            width,
            height,
        })
    }

    pub fn decode(&mut self, data: &[u8]) -> Result<Vec<Video>> {
        let packet = Packet::copy(data);
        self.decoder.send_packet(&packet)?;
        
        let mut frames = Vec::new();
        let mut frame = Video::empty();
        
        while self.decoder.receive_frame(&mut frame).is_ok() {
            let mut scaled_frame = Video::empty();
            self.scaler.run(&frame, &mut scaled_frame)?;
            frames.push(scaled_frame);
        }
        
        Ok(frames)
    }
}

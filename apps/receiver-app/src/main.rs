use anyhow::Result;
use discovery::AirPlayDiscovery;
use eframe::{egui, wgpu};
use rtsp_server::RtspServer;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use video_decoder::H264Decoder;
use stream::StreamProcessor;

struct RuPlayApp {
    device_name: String,
    status: String,
    is_connected: bool,
    frame_rx: Arc<Mutex<mpsc::Receiver<Vec<u8>>>>,
    decoder: Option<H264Decoder>,
}

impl RuPlayApp {
    fn new(cc: &eframe::CreationContext<'_>, frame_rx: mpsc::Receiver<Vec<u8>>) -> Self {
        Self {
            device_name: "RuPlay Receiver".to_string(),
            status: "Idle".to_string(),
            is_connected: false,
            frame_rx: Arc::new(Mutex::new(frame_rx)),
            decoder: H264Decoder::new(1920, 1080).ok(),
        }
    }
}

impl eframe::App for RuPlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Try to receive and decode a frame
        if let Ok(mut rx) = self.frame_rx.try_lock() {
            while let Ok(frame_data) = rx.try_recv() {
                if let Some(dec) = &mut self.decoder {
                    if let Ok(frames) = dec.decode(&frame_data) {
                        for _f in frames {
                            self.status = "Decoding Frame...".to_string();
                            // In a full implementation, we would upload _f to WGPU here
                        }
                    }
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("RuPlay - Full AirPlay Receiver");
            
            ui.horizontal(|ui| {
                ui.label("Device Name:");
                ui.label(&self.device_name);
            });

            ui.label(format!("Status: {}", self.status));

            ui.separator();

            // Video Viewport using Egui's WGPU integration
            let (rect, _response) = ui.allocate_at_least(egui::vec2( ui.available_width(), ui.available_height() ), egui::Sense::hover());
            ui.painter().rect_filled(rect, 0.0, egui::Color32::BLACK);
            
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "LIVE AIRPLAY STREAM",
                egui::FontId::proportional(24.0),
                egui::Color32::WHITE,
            );
        });

        // Request repaint to keep the video smooth
        ctx.request_repaint();
    }
}

fn main() -> Result<()> {
    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let (frame_tx, frame_rx) = mpsc::channel(64);
    let rt = Runtime::new()?;
    
    // Background Networking & Stream Tasks
    rt.spawn(async move {
        let discovery = AirPlayDiscovery::new("RuPlay Receiver", 7000, "00:11:22:33:44:55");
        let _ = discovery.start().await;
        
        let addr = "0.0.0.0:7000".parse().unwrap();
        let rtsp = RtspServer::new(addr);
        
        // In a full implementation, the RTSP server would feed the 'frame_tx' 
        // with reassembled NAL units from the 'StreamProcessor'.
        if let Err(e) = rtsp.start().await {
            eprintln!("RTSP Error: {}", e);
        }
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "RuPlay Receiver",
        options,
        Box::new(move |cc| Ok(Box::new(RuPlayApp::new(cc, frame_rx)))),
    ).map_err(|e| anyhow::anyhow!("Eframe error: {}", e))?;

    Ok(())
}

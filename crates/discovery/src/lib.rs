use anyhow::Result;
use std::collections::HashMap;
use tracing::info;
use uuid::Uuid;
use zeroconf::prelude::*;
use zeroconf::{MdnsService, ServiceRegistration, TxtRecord};

pub struct AirPlayDiscovery {
    name: String,
    port: u16,
    device_id: String,
}

impl AirPlayDiscovery {
    pub fn new(name: &str, port: u16, device_id: &str) -> Self {
        Self {
            name: name.to_string(),
            port,
            device_id: device_id.to_string(),
        }
    }

    pub async fn start(&self) -> Result<()> {
        let mut service = MdnsService::new(
            zeroconf::ServiceType::new("airplay", "tcp")?,
            self.port,
        );

        service.set_name(&self.name);

        let mut txt = TxtRecord::new();
        txt.insert("deviceid", &self.device_id)?;
        txt.insert("features", "0x4a7ffff")?; // Core AirPlay features
        txt.insert("model", "AppleTV3,2")?;
        txt.insert("protovers", "1.0")?;
        txt.insert("srcvers", "101.28")?;
        txt.insert("vv", "2")?;
        txt.insert("pi", &Uuid::new_v4().to_string())?; // Persistent ID
        txt.insert("flags", "0x4")?;

        service.set_txt_record(txt);

        info!("Registering AirPlay service: {} on port {}", self.name, self.port);

        let registration = service.register()?;
        
        // In a real implementation, we'd need to keep the registration alive
        // and handle service updates. For now, we'll just log it.
        info!("Service registered successfully: {:?}", registration.id());

        Ok(())
    }
}

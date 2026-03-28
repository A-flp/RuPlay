use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::info;
use uuid::Uuid;

pub struct AirPlaySession {
    pub id: String,
    pub device_id: String,
    pub last_cseq: u32,
    // Add encryption keys and stream state here later
}

pub struct SessionManager {
    sessions: Arc<Mutex<HashMap<String, Arc<AirPlaySession>>>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create_session(&self, device_id: &str) -> Arc<AirPlaySession> {
        let session_id = Uuid::new_v4().to_string();
        let session = Arc::new(AirPlaySession {
            id: session_id.clone(),
            device_id: device_id.to_string(),
            last_cseq: 0,
        });

        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session_id, session.clone());
        
        info!("Created new AirPlay session: {}", session.id);
        session
    }

    pub fn get_session(&self, session_id: &str) -> Option<Arc<AirPlaySession>> {
        let sessions = self.sessions.lock().unwrap();
        sessions.get(session_id).cloned()
    }

    pub fn remove_session(&self, session_id: &str) {
        let mut sessions = self.sessions.lock().unwrap();
        if let Some(_session) = sessions.remove(session_id) {
            info!("Removed AirPlay session: {}", session_id);
        }
    }
}

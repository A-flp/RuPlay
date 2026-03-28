use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, error, info};

pub struct RtspServer {
    addr: SocketAddr,
}

struct RtspRequest {
    method: String,
    uri: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

impl RtspServer {
    pub fn new(addr: SocketAddr) -> Self {
        Self { addr }
    }

    pub async fn start(&self) -> Result<()> {
        let listener = TcpListener::bind(self.addr).await?;
        info!("RTSP server listening on {}", self.addr);

        loop {
            let (stream, peer_addr) = listener.accept().await?;
            info!("New RTSP connection from {}", peer_addr);

            tokio::spawn(async move {
                if let Err(e) = handle_rtsp_connection(stream).await {
                    error!("Error handling RTSP connection from {}: {}", peer_addr, e);
                }
            });
        }
    }
}

async fn handle_rtsp_connection(mut stream: TcpStream) -> Result<()> {
    let mut buffer = vec![0u8; 8192];
    loop {
        let n = stream.read(&mut buffer).await?;
        if n == 0 {
            break;
        }

        let request_str = String::from_utf8_lossy(&buffer[..n]);
        let request = parse_rtsp_request(&request_str, &buffer[..n])?;

        info!("RTSP request: {} {}", request.method, request.uri);

        let cseq = request.headers.get("CSeq").cloned().unwrap_or_else(|| "0".to_string());
        let response = match request.method.as_str() {
            "OPTIONS" => {
                format!(
                    "RTSP/1.0 200 OK\r\n\
                     CSeq: {}\r\n\
                     Public: ANNOUNCE, SETUP, RECORD, PAUSE, TEARDOWN, SET_PARAMETER, GET_PARAMETER, OPTIONS\r\n\
                     \r\n",
                    cseq
                )
            }
            "ANNOUNCE" => {
                format!(
                    "RTSP/1.0 200 OK\r\n\
                     CSeq: {}\r\n\
                     \r\n",
                    cseq
                )
            }
            "SETUP" => {
                format!(
                    "RTSP/1.0 200 OK\r\n\
                     CSeq: {}\r\n\
                     Transport: RTP/AVP/TCP;unicast;interleaved=0-1\r\n\
                     Session: 1\r\n\
                     \r\n",
                    cseq
                )
            }
            "RECORD" => {
                format!(
                    "RTSP/1.0 200 OK\r\n\
                     CSeq: {}\r\n\
                     Session: 1\r\n\
                     \r\n",
                    cseq
                )
            }
            "GET_PARAMETER" | "SET_PARAMETER" => {
                format!(
                    "RTSP/1.0 200 OK\r\n\
                     CSeq: {}\r\n\
                     \r\n",
                    cseq
                )
            }
            _ => {
                format!(
                    "RTSP/1.0 405 Method Not Allowed\r\n\
                     CSeq: {}\r\n\
                     \r\n",
                    cseq
                )
            }
        };

        stream.write_all(response.as_bytes()).await?;
    }
    Ok(())
}

fn parse_rtsp_request(request_str: &str, raw: &[u8]) -> Result<RtspRequest> {
    let mut lines = request_str.lines();
    let first_line = lines.next().ok_or_else(|| anyhow!("Empty request"))?;
    let mut parts = first_line.split_whitespace();
    
    let method = parts.next().ok_or_else(|| anyhow!("Missing method"))?.to_string();
    let uri = parts.next().ok_or_else(|| anyhow!("Missing URI"))?.to_string();
    
    let mut headers = HashMap::new();
    let mut body_start = 0;
    
    for (i, line) in request_str.lines().enumerate() {
        if i == 0 { continue; }
        if line.is_empty() {
            // End of headers
            body_start = request_str.find("\r\n\r\n").map(|p| p + 4).unwrap_or(raw.len());
            break;
        }
        
        let mut hparts = line.splitn(2, ':');
        if let (Some(name), Some(value)) = (hparts.next(), hparts.next()) {
            headers.insert(name.trim().to_string(), value.trim().to_string());
        }
    }
    
    let body = raw[body_start.min(raw.len())..].to_vec();
    
    Ok(RtspRequest {
        method,
        uri,
        headers,
        body,
    })
}

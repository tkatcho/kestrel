//! QUIC / Media-over-QUIC transport layer & optional `iroh` P2P DM transport.
//!
//! - Server chat & signaling: `quinn` bidirectional QUIC streams (M1)
//! - Server voice & multi-stream video: `quinn` + `moq-net`/`moq-transport` isolated per-stream tracks (M2–M3)
//! - Browser Guest Voice: WebTransport over HTTP/3 (M4)
//! - 1-on-1 trusted DMs: Optional `iroh` QUIC P2P with relay fallback (M4)

use std::net::SocketAddr;

use async_trait::async_trait;
use kestrel_proto::error::{ProtoError, Result};
use kestrel_proto::traits::ControlTransport;
use kestrel_proto::wire::{ClientFrame, ServerFrame};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, mpsc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuicTransportConfig {
    pub bind_addr: SocketAddr,
    pub max_idle_timeout_ms: u64,
    pub keep_alive_interval_ms: u64,
    pub allow_p2p_dms: bool,
}

impl Default for QuicTransportConfig {
    fn default() -> Self {
        Self {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], 7400)),
            max_idle_timeout_ms: 30_000,
            keep_alive_interval_ms: 5_000,
            allow_p2p_dms: true,
        }
    }
}

/// Deterministic in-memory transport pair for fast, socket-free headless integration tests.
pub struct InMemoryClientTransport {
    tx: mpsc::Sender<ClientFrame>,
    rx: Mutex<mpsc::Receiver<ServerFrame>>,
}

pub struct InMemoryServerEndpoint {
    pub rx: mpsc::Receiver<ClientFrame>,
    pub tx: mpsc::Sender<ServerFrame>,
}

#[must_use]
pub fn in_memory_transport_pair(
    buffer: usize,
) -> (InMemoryClientTransport, InMemoryServerEndpoint) {
    let (c_tx, s_rx) = mpsc::channel(buffer);
    let (s_tx, c_rx) = mpsc::channel(buffer);
    (
        InMemoryClientTransport {
            tx: c_tx,
            rx: Mutex::new(c_rx),
        },
        InMemoryServerEndpoint { rx: s_rx, tx: s_tx },
    )
}

#[async_trait]
impl ControlTransport for InMemoryClientTransport {
    async fn send(&self, frame: ClientFrame) -> Result<()> {
        self.tx
            .send(frame)
            .await
            .map_err(|e| ProtoError::Transport(e.to_string()))
    }

    async fn recv(&self) -> Result<ServerFrame> {
        let mut guard = self.rx.lock().await;
        guard
            .recv()
            .await
            .ok_or_else(|| ProtoError::Transport("in-memory transport closed".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn in_memory_transport_delivers_frames() {
        let (client, mut server) = in_memory_transport_pair(8);
        client.send(ClientFrame::LeaveVoice).await.expect("send");
        let received = server.rx.recv().await.expect("recv");
        assert_eq!(received, ClientFrame::LeaveVoice);

        server
            .tx
            .send(ServerFrame::Authenticated {
                server_name: "Kestrel Studio".to_string(),
                protocol_version: 1,
            })
            .await
            .expect("send server frame");
        let ack = client.recv().await.expect("recv ack");
        assert!(matches!(ack, ServerFrame::Authenticated { .. }));
    }
}

pub mod blob_store;

use std::path::PathBuf;

use kestrel_transport::QuicTransportConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub server_name: String,
    pub data_dir: PathBuf,
    pub max_attachment_bytes: u64,
    pub transport: QuicTransportConfig,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            server_name: "Kestrel Studio".to_string(),
            data_dir: PathBuf::from("./data"),
            max_attachment_bytes: blob_store::FsBlobStore::DEFAULT_MAX_BLOB_BYTES,
            transport: QuicTransportConfig::default(),
        }
    }
}

impl ServerConfig {
    #[must_use]
    pub fn sqlite_path(&self) -> PathBuf {
        self.data_dir.join("kestrel.sqlite")
    }

    #[must_use]
    pub fn blobs_dir(&self) -> PathBuf {
        self.data_dir.join("blobs")
    }
}

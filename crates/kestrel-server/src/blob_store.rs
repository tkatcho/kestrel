//! Local disk content-addressed `BlobStore` (`./data/blobs/<h[0..2]>/<h[2..4]>/<hash>`).
//!
//! Raw images, thumbnails, and E2EE DM attachments live here rather than inside SQLite,
//! giving automatic BLAKE3 deduplication, atomic writes, and zero DB bloat.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use bytes::Bytes;
use kestrel_crypto::blake3_hash;
use kestrel_proto::error::{ProtoError, Result};
use kestrel_proto::ids::Blake3Hash;
use kestrel_proto::traits::BlobStore;
use tokio::fs;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct FsBlobStore {
    root: PathBuf,
    max_blob_bytes: u64,
}

impl FsBlobStore {
    /// Default 50 MiB upload cap per attachment (configurable per self-hosted server).
    pub const DEFAULT_MAX_BLOB_BYTES: u64 = 50 * 1024 * 1024;

    #[must_use]
    pub fn new(root: impl Into<PathBuf>, max_blob_bytes: u64) -> Self {
        Self {
            root: root.into(),
            max_blob_bytes,
        }
    }

    #[must_use]
    pub fn blob_path(&self, hash: &Blake3Hash) -> PathBuf {
        let (p1, p2, full) = hash.shard_segments();
        self.root.join(p1).join(p2).join(full)
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[async_trait]
impl BlobStore for FsBlobStore {
    async fn put(&self, data: Bytes) -> Result<Blake3Hash> {
        let size = data.len() as u64;
        if size > self.max_blob_bytes {
            return Err(ProtoError::PayloadTooLarge {
                size,
                max: self.max_blob_bytes,
            });
        }

        let data_for_hash = data.clone();
        let hash = tokio::task::spawn_blocking(move || blake3_hash(&data_for_hash))
            .await
            .map_err(|e| ProtoError::Storage(format!("hash task failed: {e}")))??;

        let final_path = self.blob_path(&hash);
        if fs::try_exists(&final_path)
            .await
            .map_err(|e| ProtoError::Storage(e.to_string()))?
        {
            // Automatic content-addressed deduplication!
            return Ok(hash);
        }

        if let Some(parent) = final_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| ProtoError::Storage(e.to_string()))?;
        }

        // Atomic write-then-rename prevents torn reads on concurrent downloads.
        let tmp_path = final_path.with_extension(format!("tmp-{}", Uuid::now_v7()));
        fs::write(&tmp_path, &data)
            .await
            .map_err(|e| ProtoError::Storage(e.to_string()))?;

        match fs::rename(&tmp_path, &final_path).await {
            Ok(()) => Ok(hash),
            Err(_) if fs::try_exists(&final_path).await.unwrap_or(false) => {
                let _ = fs::remove_file(&tmp_path).await;
                Ok(hash)
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp_path).await;
                Err(ProtoError::Storage(e.to_string()))
            }
        }
    }

    async fn get(&self, hash: &Blake3Hash) -> Result<Bytes> {
        let path = self.blob_path(hash);
        let bytes = fs::read(&path).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ProtoError::NotFound(format!("{hash}: {e}"))
            } else {
                ProtoError::Storage(format!("failed reading blob {hash}: {e}"))
            }
        })?;
        Ok(Bytes::from(bytes))
    }

    async fn exists(&self, hash: &Blake3Hash) -> Result<bool> {
        fs::try_exists(self.blob_path(hash))
            .await
            .map_err(|e| ProtoError::Storage(e.to_string()))
    }

    async fn delete(&self, hash: &Blake3Hash) -> Result<()> {
        let path = self.blob_path(hash);
        match fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(ProtoError::Storage(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn put_deduplicates_and_roundtrips_blobs() {
        let tmp_dir = std::env::temp_dir().join(format!("kestrel-blobs-{}", Uuid::now_v7()));
        let store = FsBlobStore::new(&tmp_dir, 1024);

        let payload = Bytes::from_static(b"png-header-mock-image-bytes");
        let h1 = store.put(payload.clone()).await.expect("put 1");
        let h2 = store.put(payload.clone()).await.expect("put 2 dedup");
        assert_eq!(h1, h2);
        assert!(store.exists(&h1).await.expect("exists"));
        assert_eq!(store.get(&h1).await.expect("get"), payload);

        let too_big = Bytes::from(vec![0u8; 2048]);
        assert!(matches!(
            store.put(too_big).await,
            Err(ProtoError::PayloadTooLarge { .. })
        ));

        store.delete(&h1).await.expect("delete");
        assert!(!store.exists(&h1).await.expect("deleted"));
        assert!(matches!(store.get(&h1).await, Err(ProtoError::NotFound(_))));
        let _ = fs::remove_dir_all(&tmp_dir).await;
    }
}

use anyhow::Result;
use reqwest::Client;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Semaphore;
use futures::stream::{self, StreamExt};
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub total: usize,
    pub completed: usize,
    pub current_file: String,
    pub failed: Vec<String>,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
}

/// Download a single file, verifying SHA1 if provided.
/// Returns true if the file was actually downloaded (not cached).
pub async fn download_file(client: &Client, item: &DownloadItem) -> Result<bool> {
    // Check if file exists and has correct hash
    if item.path.exists() {
        if let Some(ref expected_sha1) = item.sha1 {
            if let Ok(true) = crate::utils::hash::verify_sha1(&item.path, expected_sha1) {
                return Ok(false); // Already cached
            }
        } else if let Some(expected_size) = item.size {
            if let Ok(metadata) = std::fs::metadata(&item.path) {
                if metadata.len() == expected_size {
                    return Ok(false); // Size matches, assume good
                }
            }
        } else {
            return Ok(false); // No hash to verify, file exists
        }
    }

    // Create parent directory
    if let Some(parent) = item.path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Download
    let response = client.get(&item.url).send().await?;
    if !response.status().is_success() {
        anyhow::bail!("HTTP {} for {}", response.status(), item.url);
    }

    let bytes = response.bytes().await?;
    std::fs::write(&item.path, &bytes)?;

    // Verify hash
    if let Some(ref expected_sha1) = item.sha1 {
        if !crate::utils::hash::verify_sha1(&item.path, expected_sha1)? {
            std::fs::remove_file(&item.path)?;
            anyhow::bail!("SHA1 mismatch for {}", item.display_name);
        }
    }

    Ok(true)
}

/// Pre-filter download items: keep only files that are missing or have wrong size.
/// This avoids expensive SHA1 hashing on every launch for files that clearly exist
/// and match the expected size.
pub fn filter_needed(items: Vec<DownloadItem>) -> (Vec<DownloadItem>, usize) {
    let total = items.len();
    let needed: Vec<DownloadItem> = items
        .into_iter()
        .filter(|item| {
            if !item.path.exists() {
                return true; // Missing — need to download
            }
            // If we have an expected size, check it (very fast — just a stat call)
            if let Some(expected_size) = item.size {
                if let Ok(metadata) = std::fs::metadata(&item.path) {
                    if metadata.len() == expected_size {
                        return false; // Exists with correct size — skip
                    }
                    return true; // Wrong size — re-download
                }
            }
            // File exists, no size to check — assume good
            false
        })
        .collect();
    let skipped = total - needed.len();
    (needed, skipped)
}

/// Download multiple files concurrently with progress reporting
pub async fn download_files(
    client: &Client,
    items: Vec<DownloadItem>,
    max_concurrent: usize,
    progress_tx: Option<tokio::sync::mpsc::UnboundedSender<DownloadProgress>>,
) -> Result<()> {
    let total = items.len();
    let completed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let bytes_downloaded = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let failed = Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let bytes_total: u64 = items.iter().filter_map(|i| i.size).sum();
    let semaphore = Arc::new(Semaphore::new(max_concurrent));

    let _results = stream::iter(items.into_iter().map(|item| {
        let client = client.clone();
        let semaphore = semaphore.clone();
        let completed = completed.clone();
        let bytes_downloaded = bytes_downloaded.clone();
        let failed = failed.clone();
        let progress_tx = progress_tx.clone();

        async move {
            let _permit = semaphore.acquire().await.unwrap();
            let name = item.display_name.clone();
            let size = item.size.unwrap_or(0);

            match download_file(&client, &item).await {
                Ok(_) => {
                    let c = completed.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    let bd = bytes_downloaded.fetch_add(size, std::sync::atomic::Ordering::Relaxed) + size;
                    if let Some(ref tx) = progress_tx {
                        let _ = tx.send(DownloadProgress {
                            total,
                            completed: c,
                            current_file: name,
                            failed: vec![],
                            bytes_downloaded: bd,
                            bytes_total,
                        });
                    }
                }
                Err(e) => {
                    warn!("Failed to download {}: {}", name, e);
                    completed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let mut f = failed.lock().await;
                    f.push(format!("{}: {}", name, e));
                }
            }
        }
    }))
    .buffer_unordered(max_concurrent)
    .collect::<Vec<()>>()
    .await;

    let failed_items = failed.lock().await;
    if !failed_items.is_empty() {
        warn!("{} downloads failed", failed_items.len());
        for f in failed_items.iter() {
            warn!("  - {}", f);
        }
    }

    info!("Download complete: {}/{} files", total - failed_items.len(), total);
    Ok(())
}

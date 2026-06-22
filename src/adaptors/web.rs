use crate::adaptors::Adaptor;
use anyhow::Context;
use chaser_oxide::{Browser, BrowserConfig};
use futures::StreamExt;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
pub struct WebAdaptor {
    pub name: String,
    pub url: String,
    pub chrome_path: Option<String>,
    pub wait_seconds: Option<u64>,
}

impl WebAdaptor {
    async fn check_async(&self, snapshot_folder: PathBuf) -> anyhow::Result<Option<String>> {
        // Build browser config
        let mut builder = BrowserConfig::builder();
        
        // Use custom chrome path if configured
        if let Some(ref path) = self.chrome_path {
            builder = builder.chrome_executable(path);
        }

        // Configure standard options for reliable scraping
        let config = builder
            .new_headless_mode()
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to build browser config: {}", e))?;

        // Launch the stealth browser
        let (mut browser, mut handler) = Browser::launch(config)
            .await
            .context("Failed to launch stealth browser")?;

        // Spawn browser handler to process internal events in the background
        let handler_task = tokio::spawn(async move {
            while let Some(result) = handler.next().await {
                if result.is_err() {
                    break;
                }
            }
        });

        // Open a page and navigate
        let page = browser
            .new_page(self.url.as_str())
            .await
            .context("Failed to open a new page in stealth browser")?;

        page.goto(self.url.as_str())
            .await
            .context("Failed to navigate to target URL")?;

        // Wait to allow redirections, JS loads, and CAPTCHA bypasses to settle
        let wait_secs = self.wait_seconds.unwrap_or(10);
        println!("Waiting {} seconds for page to load and settle...", wait_secs);
        tokio::time::sleep(tokio::time::Duration::from_secs(wait_secs)).await;

        // Retrieve the visible text of the page
        let body: String = page
            .evaluate("document.body ? document.body.innerText : (document.documentElement ? document.documentElement.innerText : '')")
            .await
            .context("Failed to evaluate innerText on page")?
            .into_value()
            .context("Failed to deserialize page text value")?;

        // Close the browser to release memory and resources
        let _ = browser.close().await;
        let _ = handler_task.await;

        // Ensure snapshot folder exists
        if !snapshot_folder.exists() {
            std::fs::create_dir_all(&snapshot_folder)
                .context("Failed to create snapshot directory")?;
        }

        let snapshot_path = snapshot_folder.join(format!("{}.txt", self.name));

        if !snapshot_path.exists() {
            std::fs::write(&snapshot_path, &body)
                .context("Failed to save initial web snapshot")?;
            let msg = format!(
                "Web page '{}' snapshot was created and marked as updated.\nURL: {}\n\nContent:\n{}",
                self.name, self.url, body
            );
            return Ok(Some(msg));
        }

        let existing = std::fs::read_to_string(&snapshot_path)
            .context("Failed to read existing snapshot file")?;

        if body != existing {
            std::fs::write(&snapshot_path, &body)
                .context("Failed to update snapshot file")?;
            let msg = format!(
                "Web page '{}' has changed.\nURL: {}\n\nOld:\n{}\n\nNew:\n{}",
                self.name, self.url, existing, body
            );
            Ok(Some(msg))
        } else {
            Ok(None)
        }
    }
}

impl Adaptor for WebAdaptor {
    fn name(&self) -> &str {
        &self.name
    }

    fn check(&self, snapshot_folder: PathBuf) -> anyhow::Result<Option<String>> {
        // Run async code in a synchronous context using a fresh Tokio runtime
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .context("Failed to build Tokio runtime for WebAdaptor")?;

        rt.block_on(self.check_async(snapshot_folder))
    }
}

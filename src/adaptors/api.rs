use crate::adaptors::Adaptor;
use anyhow::Context;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
pub struct ApiAdaptor {
    pub name: String,
    pub url: String,
}

impl Adaptor for ApiAdaptor {
    fn name(&self) -> &str {
        &self.name
    }

    fn check(&self, snapshot_folder: PathBuf) -> anyhow::Result<Option<String>> {
        let body = reqwest::blocking::get(&self.url)
            .context("Failed to fetch api")?
            .text()
            .context("Failed to get text from api response")?;
        
        if !snapshot_folder.exists() {
            std::fs::create_dir_all(&snapshot_folder)
                .context("Failed to create snapshot folder")?;
        }

        let snapshot_path = snapshot_folder.join(&self.name);

        if !snapshot_path.exists() {
            std::fs::write(&snapshot_path, &body)
                .context("Failed to write snapshot file")?;
            let msg = format!(
                "API '{}' snapshot was created and marked as updated.\nURL: {}\n\nContent:\n{}",
                self.name, self.url, body
            );
            return Ok(Some(msg));
        }

        let existing = std::fs::read_to_string(&snapshot_path)
            .context("Failed to read snapshot file")?;

        if body != existing {
            std::fs::write(&snapshot_path, &body)
                .context("Failed to update snapshot file")?;
            let msg = format!(
                "API '{}' has changed.\nURL: {}\n\nOld:\n{}\n\nNew:\n{}",
                self.name, self.url, existing, body
            );
            Ok(Some(msg))
        } else {
            Ok(None)
        }
    }
}
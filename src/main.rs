use crate::cli::Cli;
use crate::adaptors::Adaptor;
use crate::adaptors::api::ApiAdaptor;
use crate::adaptors::web::WebAdaptor;
use clap::Parser;
use serde::Deserialize;
use std::path::PathBuf;
use anyhow::Context;

pub mod adaptors;
mod cli;

#[derive(Deserialize)]
struct Config {
    snapshot_folder: PathBuf,
    webhook_url: String,
    api: Option<Vec<ApiAdaptor>>,
    web: Option<Vec<WebAdaptor>>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Read and parse TOML config
    let config_content = std::fs::read_to_string(&cli.config)
        .with_context(|| format!("Failed to read configuration file: {:?}", cli.config))?;
    let config: Config = toml::from_str(&config_content)
        .context("Failed to parse TOML configuration")?;

    // Determine the snapshot folder: CLI arg takes precedence over TOML config, fallback to default
    let snapshot_folder = config.snapshot_folder;

    // Collect all adaptors
    let mut adaptors: Vec<Box<dyn Adaptor>> = Vec::new();
    if let Some(list) = config.api {
        for adaptor in list {
            adaptors.push(Box::new(adaptor));
        }
    }
    if let Some(list) = config.web {
        for adaptor in list {
            adaptors.push(Box::new(adaptor));
        }
    }

    if adaptors.is_empty() {
        println!("No adaptors found in the configuration file.");
        return Ok(());
    }

    for adaptor in adaptors {
        let name = adaptor.name();
        println!("Checking adaptor '{}'...", name);
        match adaptor.check(snapshot_folder.clone()) {
            Ok(Some(msg)) => {
                println!("Change detected for '{}'!", name);
                println!("{}", msg);
                match send_webhook(&config.webhook_url, &msg) {
                    Ok(_) => println!("Successfully sent notification to webhook."),
                    Err(e) => eprintln!("Failed to send webhook notification: {:?}", e),
                }
            }
            Ok(None) => {
                println!("No changes for '{}'.", name);
            }
            Err(e) => {
                eprintln!("Error checking adaptor '{}': {:?}", name, e);
                match send_webhook(&config.webhook_url, "Error with adaptor") {
                    Ok(_) => println!("Successfully sent notification to webhook."),
                    Err(e) => eprintln!("Failed to send webhook notification: {:?}", e),
                }
            }
        }
    }

    Ok(())
}

fn send_webhook(url: &str, message: &str) -> anyhow::Result<()> {
    let mut payload = std::collections::HashMap::new();
    let truncated: String = message.chars().take(1000).collect();
    payload.insert("content", truncated);

    let client = reqwest::blocking::Client::new();
    let res = client.post(url)
        .json(&payload)
        .send()
        .context("Failed to send HTTP POST request to webhook")?;

    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().unwrap_or_default();
        anyhow::bail!("Webhook request returned failure status {}: {}", status, body);
    }

    Ok(())
}

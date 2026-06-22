use std::path::PathBuf;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Path to the TOML configuration file containing the adaptors
    pub config: PathBuf,
}

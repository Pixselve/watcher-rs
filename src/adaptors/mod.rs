use std::path::PathBuf;

pub mod api;
pub mod web;

pub trait Adaptor {
    fn name(&self) -> &str;
    fn check(&self, snapshot_folder: PathBuf) -> anyhow::Result<Option<String>>;
}

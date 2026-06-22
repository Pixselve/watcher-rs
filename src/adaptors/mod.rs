use std::path::PathBuf;

pub mod api;

pub trait Adaptor {
    fn check(&self, snapshot_folder: PathBuf) -> anyhow::Result<Option<String>>;
}

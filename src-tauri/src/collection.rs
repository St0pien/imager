use crate::common::ImagerAppError;
use std::{fmt::Debug, path::Path};

pub mod sqlite;

pub trait Collection: Debug + Send + Sync {
    fn import_images(&self, paths: Vec<&str>) -> Result<(), ImagerAppError>;
}

pub trait CollectionManager: Debug + Send + Sync {
    type Collection: Collection;

    fn collection_exists(&self, path: &Path) -> bool;
    fn create_collection(&self, path: &Path) -> Result<Self::Collection, ImagerAppError>;
    fn open_collection(&self, path: &Path) -> Result<Self::Collection, ImagerAppError>;
}

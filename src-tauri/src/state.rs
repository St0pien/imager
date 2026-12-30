use std::sync::{Arc, RwLock};

use crate::collection::{Collection, CollectionManager};

#[derive(Debug)]
pub struct AppState {
    pub active_collection: RwLock<Option<Arc<Collection>>>,
    pub collection_manager: CollectionManager,
}

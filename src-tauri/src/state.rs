use std::sync::{Arc, RwLock};

use crate::collection::CollectionManager;

#[derive(Debug)]
pub struct AppState<M: CollectionManager> {
    pub active_collection: RwLock<Option<Arc<M::Collection>>>,
    pub collection_manager: M,
}

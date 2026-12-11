use crate::db::database::DBPool;

/// The auction-domain repositories.
///
/// One handle for the whole domain: every domain trait is implemented on this
/// struct, so the container hands the controllers `Arc<dyn I*Repository>`
/// views of the same pool-backed object — the shape the domain had before the
/// port, now backed by the async pool instead of `spawn_blocking`.
#[derive(Clone)]
pub struct DomainRepository {
    pub db: DBPool,
}

impl DomainRepository {
    pub fn new(pool: DBPool) -> Self {
        Self { db: pool }
    }
}

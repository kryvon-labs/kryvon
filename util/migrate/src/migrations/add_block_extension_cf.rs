use kryvon_db::{Result, RocksDB};
use kryvon_db_migration::{Migration, ProgressBar};
use std::sync::Arc;

pub struct AddBlockExtensionColumnFamily;

const VERSION: &str = "20210727100000";

impl Migration for AddBlockExtensionColumnFamily {
    fn migrate(
        &self,
        db: RocksDB,
        _pb: Arc<dyn Fn(u64) -> ProgressBar + Send + Sync>,
    ) -> Result<RocksDB> {
        Ok(db)
    }

    fn version(&self) -> &str {
        VERSION
    }

    fn expensive(&self) -> bool {
        false
    }
}

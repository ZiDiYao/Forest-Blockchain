//! Persistence contracts for immutable generated artifacts and world revisions.
//!
//! SQLite, filesystem caching, migrations, and remote object storage adapters are
//! intentionally deferred. This crate currently defines metadata, not a store.

use forest_model::{ObjectId, Revision};
use serde::{Deserialize, Serialize};

/// Metadata linking one accepted object revision to its generated output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredArtifact {
    pub object_id: ObjectId,
    pub revision: Revision,
    /// Opaque storage reference, not a path to be trusted or opened directly.
    pub output_ref: String,
}

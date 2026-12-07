//! Shared-world state and policy contracts, independent of rendering.
//!
//! This foundation does not yet apply permissions, schedule builds, or commit
//! revisions. A dependency records an observed revision, not authority to edit it.

use forest_model::{ObjectId, Revision};
use serde::{Deserialize, Serialize};

/// How an author intends a generated object to track a dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyPolicy {
    /// Keep using the recorded revision until the author explicitly changes it.
    Fixed,
    /// Permit regeneration when an accepted dependency revision changes.
    Follow,
}

/// An object revision read during one generation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectDependency {
    pub object_id: ObjectId,
    pub revision: Revision,
    pub policy: DependencyPolicy,
}

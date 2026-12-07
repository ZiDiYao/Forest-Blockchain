//! Engine-independent identifiers shared by the desktop client and world nodes.
//!
//! These are provisional data contracts. Identifier allocation, signed revisions,
//! and the full creation format are intentionally not implemented here yet.

use serde::{Deserialize, Serialize};

/// The stable identity of one world object, independent of its revisions.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObjectId(pub String);

/// An immutable revision reference. Its encoding will be fixed by the protocol.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Revision(pub String);

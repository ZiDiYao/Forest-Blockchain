//! Provisional network message contracts shared by clients and world nodes.
//!
//! Transport, authentication, subscriptions, and compatibility negotiation are
//! not implemented by this crate's initial scaffold.

use serde::{Deserialize, Serialize};

/// Initial development protocol version; no stable wire compatibility yet.
pub const PROTOCOL_VERSION: u16 = 1;

/// Metadata a node can expose before accepting versioned world messages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeHello {
    pub protocol_version: u16,
    pub software_version: String,
}

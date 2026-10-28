//! The types of `disconnect`, which a module calls to close client connections,
//! and of the `disconnect_client` lifecycle reducer, which runs for each such call.

use crate::{ConnectionId, Identity};
use spacetimedb_sats::SpacetimeType;

/// The connections that `disconnect` closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SpacetimeType)]
// `By` alone is too generic a name for a module's typespace,
// where it would meet the module's own types.
#[sats(crate = crate, name = "DisconnectBy")]
pub enum By {
    /// Every connection of this identity.
    /// Inside `client_connected`, the connection being set up is left out.
    Identity(Identity),

    /// This one connection.
    ConnectionId(ConnectionId),
}

impl From<Identity> for By {
    fn from(identity: Identity) -> Self {
        By::Identity(identity)
    }
}

impl From<ConnectionId> for By {
    fn from(connection_id: ConnectionId) -> Self {
        By::ConnectionId(connection_id)
    }
}

/// Whether `disconnect` waits for the calling transaction to commit.
///
/// | Calling transaction | `Yes`                        | `No`                           |
/// |---------------------|------------------------------|--------------------------------|
/// | commits             | disconnects after the commit | disconnects after the commit   |
/// | fails               | doesn't disconnect           | disconnects after the rollback |
#[derive(Debug, Clone, Copy, PartialEq, Eq, SpacetimeType)]
#[sats(crate = crate)]
pub enum Transactional {
    Yes,

    No,
}

/// What the `disconnect_client` reducer receives for one call of `disconnect`.
#[derive(Debug, Clone, PartialEq, Eq, SpacetimeType)]
#[sats(crate = crate)]
pub struct Disconnected {
    /// The identity whose connections are closed.
    /// `None` when `disconnect` named a `ConnectionId`
    /// that has no open connection when the request runs.
    pub identity: Option<Identity>,

    /// The closed connections; empty when there are none.
    pub connection_ids: Vec<ConnectionId>,
}

/// Why `disconnect` refused a request. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, SpacetimeType)]
#[sats(crate = crate)]
pub enum DisconnectError {
    /// Called inside `disconnect_client` or `client_disconnected`.
    OngoingDisconnect,

    /// Called inside `client_connected` with the `ConnectionId` of the connection being set up.
    /// To refuse that connection, return an error from `client_connected`.
    OwnConnection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_from_identity_targets_every_connection_of_that_identity() {
        let identity = Identity::ONE;

        assert_eq!(By::from(identity), By::Identity(identity));
    }

    #[test]
    fn by_from_connection_id_targets_that_one_connection() {
        let connection_id = ConnectionId::from_u128(1);

        assert_eq!(By::from(connection_id), By::ConnectionId(connection_id));
    }
}

// SPDX-License-Identifier: GPL-3.0-only
//! Helpers the integration tests share.

use raul_testkit as _;

use std::sync::Arc;

/// Nexus with no key stored and no network: what a machine with nothing saved gives.
pub fn no_nexus() -> raul_ui_service::nexus::NexusDeps {
    struct NoKey;
    impl raul_core::nexus::KeyStore for NoKey {
        fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
            Ok(None)
        }
        fn set(&self, _: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
            Err(raul_core::nexus::KeyError::Unavailable(
                "no keyring in tests".into(),
            ))
        }
        fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
            Ok(())
        }
    }
    struct Offline;
    impl raul_core::nexus::Transport for Offline {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Err(raul_core::nexus::TransportError("offline in tests".into()))
        }
    }
    raul_ui_service::nexus::NexusDeps {
        keyring: Arc::new(NoKey),
        transport: Arc::new(Offline),
        env: None,
    }
}

pub mod installed;

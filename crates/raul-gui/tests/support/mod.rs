// SPDX-License-Identifier: GPL-3.0-only
//! Shared helpers of the window tests.

use raul_core::nexus::{KeyError, KeyStore, Request, Response, Secret, Transport, TransportError};
use raul_ui_service::nexus::NexusDeps;
use std::sync::Arc;

/// A keyring with no key in it, so a test window never reads the machine's keychain.
pub struct NoKey;

impl KeyStore for NoKey {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        Ok(None)
    }
    fn set(&self, _: &Secret) -> Result<(), KeyError> {
        Ok(())
    }
    fn clear(&self) -> Result<(), KeyError> {
        Ok(())
    }
}

/// A network that never answers, so a test window never reaches Nexus.
pub struct Offline;

impl Transport for Offline {
    fn send(&self, _: &Request) -> Result<Response, TransportError> {
        Err(TransportError("offline in tests".into()))
    }
}

/// The Nexus side of a test window: [`NoKey`] and [`Offline`].
pub fn nexus_offline() -> NexusDeps {
    NexusDeps {
        keyring: Arc::new(NoKey),
        transport: Arc::new(Offline),
        env: None,
    }
}

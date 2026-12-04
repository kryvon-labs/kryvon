//! Compatibility types for Tentacle's plain transport; no key generation or signing.
mod peer_id;
pub use peer_id::PeerId;

/// Marker required by Tentacle's generic builder.
pub trait KeyProvider: Clone + Send + Sync + 'static {}
/// The plain service never holds a cryptographic identity.
#[derive(Clone, Debug)]
pub struct NoopKeyProvider;
impl KeyProvider for NoopKeyProvider {}

/// Authenticated public keys cannot be constructed by this adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublicKey {}
impl PublicKey {
    pub fn peer_id(&self) -> PeerId {
        match *self {}
    }
    pub fn inner_ref(&self) -> &[u8] {
        match *self {}
    }
}

pub mod error {
    /// Any attempt to select an authenticated handshake fails closed.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct SecioError;
    impl std::fmt::Display for SecioError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Authenticated peer handshakes are disabled")
        }
    }
    impl std::error::Error for SecioError {}
}

pub mod handshake {
    use super::{KeyProvider, PublicKey, error::SecioError};
    /// Retained only because Tentacle compiles both handshake branches.
    pub struct Config<K>(K);
    impl<K: KeyProvider> Config<K> {
        pub fn new(key: K) -> Self {
            Self(key)
        }
        pub fn max_frame_length(self, _: usize) -> Self {
            self
        }
        pub async fn handshake<H>(self, _socket: H) -> Result<(H, PublicKey, Vec<u8>), SecioError> {
            Err(SecioError)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };

    #[test]
    fn authenticated_handshakes_fail_closed() {
        let mut future = Box::pin(handshake::Config::new(NoopKeyProvider).handshake(()));
        assert!(matches!(
            future
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err(_))
        ));
    }

    #[test]
    fn labels_have_canonical_lengths_and_known_hashes() {
        let id = PeerId::from_seed(b"abc");
        assert_eq!(
            id.digest(),
            &[
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad,
            ]
        );
        assert_eq!(PeerId::from_bytes(id.as_bytes().to_vec()).unwrap(), id);
        assert_eq!(id.to_base58().parse::<PeerId>().unwrap(), id);
        for size in 0..40 {
            if size != 34 {
                assert!(PeerId::from_bytes(vec![0; size]).is_err());
            }
        }
        assert!("x".repeat(65).parse::<PeerId>().is_err());
        let mut wrong = id.into_bytes();
        wrong[0] = 0xff;
        assert!(PeerId::from_bytes(wrong).is_err());
    }
}

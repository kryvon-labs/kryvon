//! KRYVON crypto util library.
//!
//! SQIsign transaction authorization.

#[cfg(feature = "sqisign")]
pub use kryvon_sqisign as sqisign;
#[cfg(feature = "sqisign")]
pub mod address;
#[cfg(feature = "sqisign")]
pub mod transaction;

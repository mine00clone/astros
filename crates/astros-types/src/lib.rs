//! # astros-types
//!
//! Core types and domain models for Astros Perpetual API.
//!
//! This crate contains all the data types needed to interact with the Astros API,
//! including request/response structures, domain models, and enums.
//!
//! ## Important Design Decisions
//!
//! - **No floats**: All numeric values use `Decimal` to prevent precision loss
//! - **String numbers**: API returns numbers as strings (e.g., `"3500"`, `"0.02"`),
//!   so we use custom serde deserializers
//! - **Type safety**: Strong typing with newtypes to prevent mixing up IDs

pub mod balance;
pub mod enums;
pub mod market_data;
pub mod orders;
pub mod private_queries;
pub mod primitives;
pub mod serde_helpers;
pub mod trades;
pub mod websocket;

// Re-exports for convenience
pub use balance::*;
pub use enums::*;
pub use market_data::*;
pub use orders::*;
pub use private_queries::*;
pub use primitives::*;
pub use trades::*;
pub use websocket::*;

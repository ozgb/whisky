//! # whisky
//!
//! `whisky` is built with the same pattern as [MeshJS's lower level APIs](https://meshjs.dev/apis/transaction/builderExample) where Rust Cardano developer can import directly for use.
//!
//! ## Install
//!
//! In your Rust project, run the below
//!
//! ```sh
//! cargo add whisky
//! ```
//!
//! or add the dependency in `Cargo.toml`
//!
//! ```toml
//! [dependencies]
//! whisky = "^<the-latest-version>"
//! ```
//!
//! ### Features
//!
//! All features are enabled by default. With `default-features = false`, the crate still provides
//! `csl`, `TxParser`, the Plutus data types and utilities such as `build_tx_builder`.
//!
//! | Feature | Enables |
//! | --- | --- |
//! | `evaluator` | `TxBuilder`, `WhiskyTx`, blueprints, script evaluation and parameter application |
//! | `validator` | `validate_tx` |
//! | `wallet` | `Wallet` and key encryption |
//! | `provider` | `BlockfrostProvider` and `MaestroProvider` |
//!
//! ## Getting Started
//!
//! ```rust
//! use whisky::*;
//!
//! async fn my_first_whisky_tx(
//!     recipient_address: &str,
//!     my_address: &str,
//!     inputs: &[UTxO],
//! ) -> String {
//!     let mut mesh = TxBuilder::new_core();
//!     mesh.tx_out(
//!         &recipient_address,
//!         &[Asset::new_from_str("lovelace", "1000000")],
//!     )
//!         .change_address(my_address)
//!         .select_utxos_from(inputs, 5000000)
//!         .complete(None)
//!         .await;
//!     mesh.tx_hex()
//! }
//! ```
//!
//! ## APIs
//!
//! All user facing APIs are documentation at the [builder interface](builder/struct.TxBuilder.html).
//!
#[cfg(feature = "evaluator")]
pub mod builder;
pub mod data;
pub mod parser;
#[cfg(feature = "evaluator")]
pub mod services;
#[cfg(feature = "evaluator")]
pub mod transaction;
pub mod utils;
#[cfg(feature = "evaluator")]
pub use builder::*;
pub use parser::*;
#[cfg(feature = "evaluator")]
pub use transaction::*;
pub use utils::*;
pub use whisky_common::*;
pub use whisky_csl::*;
pub use whisky_macros::*;
#[cfg(feature = "provider")]
pub use whisky_provider::*;
#[cfg(feature = "wallet")]
pub use whisky_wallet::*;

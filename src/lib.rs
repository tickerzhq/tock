//! # tock
//!
//! A language that compiles to Solana programs, and to counting rules anyone can check. You write
//! `.tock`, `tock build` turns it into Anchor Rust, and `anchor build` does the rest. Made by
//! Tickerz (tickerz.com).
//!
//! ```
//! let src = r#"
//!     declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
//!     program counter {
//!         account Counter { count: u64 }
//!         accounts Increment {
//!             #[account(mut)]
//!             counter: Account<Counter>,
//!         }
//!         instruction fn increment(ctx) -> Result<()> {
//!             add!(counter.count);
//!             Ok(())
//!         }
//!     }
//! "#;
//! let out = tock::transpile(src, &tock::Options::default()).unwrap();
//! assert!(out.rust.contains("pub fn increment(ctx: Context<Increment>) -> Result<()>"));
//! ```

mod attrs;
pub mod body;
pub mod diag;
pub mod dialect;
pub mod evolve;
pub mod files;
pub mod guard;
pub mod intent;
pub mod limits;
mod names;
pub mod old;
pub mod policy;
pub mod proof;
pub mod prove;
pub mod remap;
pub mod rule;
pub mod scaffold;
#[cfg(feature = "seal")]
pub mod seal;
pub mod shift;
pub mod sourcemap;
mod statics;
pub mod transpile;
mod types;
mod unread;
pub mod worlds;

pub use diag::{Diag, Level};
pub use sourcemap::{Pos, SourceMap};
pub use transpile::{transpile, transpile_with, Options, Output, FIXED_ERRORS};

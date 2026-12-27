//! Oncebit remembers corrections and explains why each one applies. The crate has two parts:
//!
//! - [`Index`], a small exact index in memory. The caller stores it and decides whether evidence deserves trust.
//! - [`lessons`], the rules that coding agents get back. Its functions work on the graph of a project on disk, and those
//!   that change something write there. `examples/lessons.rs` shows a capture and a recall.
//!
//! ```
//! use oncebit::{Index, Lesson, Query, Reason};
//! let rule = Lesson::new("paths", "Preserve quoted paths.")?
//!     .symbol("src/link.ts", "rewrite")?
//!     .check("quoted-paths")?;
//! let mut index = Index::default();
//! index.teach(rule)?;
//! let q = Query::default().symbol("src/link.ts", "rewrite")?;
//! assert_eq!(index.recall(&q, 3)[0].reason, Reason::Symbol);
//! # Ok::<(), oncebit::Error>(())
//! ```
#![forbid(unsafe_code)]

mod format;
mod index;
#[doc(hidden)]
pub mod links;
mod model;

#[doc(hidden)]
pub mod cli;
#[doc(hidden)]
pub mod js;
pub mod lessons;
#[doc(hidden)]
pub mod mcp;
#[doc(hidden)]
pub mod sys;
#[doc(hidden)]
pub mod yaml;

pub use index::{Index, Match, Reason};
pub use model::{Error, Lesson, Query};

//! Support for Tables of Contents
//!
//! A [`TocEntries`] collection is built from [`TocEntry`]s. Each entry is classified from a
//! [`RawTocEntry`] (the raw fields of a Q sub-channel / READ TOC track descriptor) into a
//! [`TrackEntry`], [`LeadoutEntry`] or [`InfoEntry`] where the POINT field is recognised, and
//! otherwise kept as [`TocEntry::Unknown`] raw data.

pub use error::TocError;
pub use frame::{ByteSize, Frame, Msf};
pub use tocentries::TocEntries;
pub use tocentry::{Control, Ctrl, Point, PointKind, TocEntry, TrackKind};
pub use trackno::TrackNo;

pub mod cda;
pub mod error;
mod frame;
pub mod tocentries;
pub mod tocentry;
mod trackno;

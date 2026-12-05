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

/// POINT field identifiers used by READ TOC/PMA format 0b0000 (MMC-3, section 5.23.2)
pub mod b0000 {
    use super::Point;
    /// 0b0000 format POINT identifier for Leadout
    pub const LEADOUT_TRACK_ID: Point = Point(0xAA);
}

/// POINT field identifiers used by READ TOC/PMA format 0b0010 (MMC-3, section 5.23.4)
///
/// # Note
/// This is an incomplete set of constants. Only those currently required by the crate are defined.
///
/// This crate specifically aims to support *audio CDs*, additional constants will only be added
/// if required for better audio CD handling.
///
/// # Specification
///
/// The baseline spec is in MMC-3 Table 237
///
/// CTRL | ADR | TNO | POINT | MIN | SEC | FRAME | ZERO | PMIN | PSEC | PFRAME
/// -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | --
/// 4 or 6 | 1 | 00h | 01h–63h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Start position of track | Start position of track | Start position of track
/// 4 or 6 | 1 | 00h | A0h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | First Track Number | Disc Type | 00h
/// 4 or 6 | 1 | 00h | A1h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Last Track Number | 00h | 00h
/// 4 or 6 | 1 | 00h | A2h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Start position of Lead-out | Start position of Lead-out | Start position of Lead-out
/// 4 or 6 | 5 | 00h | B0h | Start time of next possible program in the Recordable Area of the disc | Start time of next possible program in the Recordable Area of the disc | Start time of next possible program in the Recordable Area of the disc | # of pointers in Mode 5 | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc
/// 4 or 6 | 5 | 00h | B1h | 00h | 00h | 00h | 00h | # of skip interval Pointers (N≤40) | # of skip Track Pointers (N≤21) | 00h
/// 4 or 6 | 5 | 00h | B2h–B4h | Skip # | Skip # | Skip # | Skip # | Skip # | Skip # | Skip #
/// 4 or 6 | 5 | 00h | 01h–40h | Ending time for the interval that should be skipped | Ending time for the interval that should be skipped | Ending time for the interval that should be skipped | Reserved | Start time for interval that should be skipped on playback | Start time for interval that should be skipped on playback | Start time for interval that should be skipped on playback
/// 4 or 6 | 5 | 00h | C0h | Optimum recording power | Reserved | Reserved | Reserved | Start time of the first Lead-in Area of the disc | Start time of the first Lead-in Area of the disc | Start time of the first Lead-in Area of the disc
/// 4 or 6 | 5 | 00h | C1h | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP
pub mod b0010 {
    use super::Point;
    /// 0b0010 format POINT identifier for the first track number of a session
    pub const FIRST_TRACK_ID: Point = Point(0xA0);
    /// 0b0010 format POINT identifier for the last track number of a session
    pub const LAST_TRACK_ID: Point = Point(0xA1);
    /// 0b0010 format POINT identifier for Leadout
    pub const LEADOUT_TRACK_ID: Point = Point(0xA2);
}

pub mod cda;
pub mod error;
mod frame;
pub mod tocentries;
pub mod tocentry;
mod trackno;

/// Standard CD lead-in duration in frames.
///
/// According to the RedBook standard, CD audio has a 2-second lead-in area
/// at the beginning of the disc. At 75 frames per second, this equals 150 frames.
///
/// This is used as an offset when calculating absolute frame positions on the disc.
pub const LEADIN: Frame = Frame::strict_new(150);

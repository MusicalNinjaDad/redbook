//! Provides the types for handling individual TOC entries.
//!
//! # Specification
//!
//! Both relevant specifications detail almost identical data formats, which is the basis for this module.
//!
//! ## MMC 3 - 10g (§5.23.4 / Table 236)
//!
//! The response for the `READ_TOC` command, format 0010b (detailled TOC, multi-session) is defined as:
//!
//! CTRL |  ADR | TNO | POINT | MIN | SEC | FRAME | ZERO | PMIN | PSEC | PFRAME
//! -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | --
//! 4 or 6 | 1 | 00h | 01h–63h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Start position of track | Start position of track | Start position of track
//! 4 or 6 | 1 | 00h | A0h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | First Track Number | Disc Type | 00h
//! 4 or 6 | 1 | 00h | A1h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Last Track Number | 00h | 00h
//! 4 or 6 | 1 | 00h | A2h | ATIME (Absolute time) | ATIME (Absolute time) | ATIME (Absolute time) | 00h | Start position of Lead-out | Start position of Lead-out | Start position of Lead-out
//! 4 or 6 | 5 | 00h | B0h | Start time of next possible program in the Recordable Area of the disc | Start time of next possible program in the Recordable Area of the disc | Start time of next possible program in the Recordable Area of the disc | # of pointers in Mode 5 | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc | Maximum start time of outer-most Lead-out area in the Recordable Area of the disc
//! 4 or 6 | 5 | 00h | B1h | 00h | 00h | 00h | 00h | # of skip interval Pointers (N≤40) | # of skip Track Pointers (N≤21) | 00h
//! 4 or 6 | 5 | 00h | B2h–B4h | Skip # | Skip # | Skip # | Skip # | Skip # | Skip # | Skip #
//! 4 or 6 | 5 | 00h | 01h–40h | Ending time for the interval that should be skipped | Ending time for the interval that should be skipped | Ending time for the interval that should be skipped | Reserved | Start time for interval that should be skipped on playback | Start time for interval that should be skipped on playback | Start time for interval that should be skipped on playback
//! 4 or 6 | 5 | 00h | C0h | Optimum recording power | Reserved | Reserved | Reserved | Start time of the first Lead-in Area of the disc | Start time of the first Lead-in Area of the disc | Start time of the first Lead-in Area of the disc
//! 4 or 6 | 5 | 00h | C1h | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP | Copy of information from A1 point in ATIP
//!
//! ## Redbook (§17.5.1 & Fig 15)
//!
//! During the leadin - the Data-Q holds the TOC details in the following format
//! CTRL | ADR | TNO | POINT | MIN | SEC | FRAME | ZERO | PMIN | PSEC | PFRAME
//! -- | -- | -- | -- | -- | -- | -- | -- | -- | -- | --
//! [Control] | 1 | 00 | 01-99 | "the time increases" | "the time increases" | "the time increases" | 00 | absolute start position of track | absolute start position of track | absolute start position of track
//! [Control] | 1 | 00 | 0xA0 | "the time increases" | "the time increases" | "the time increases" | 00 | TNO of first track on the disc | 00 | 00
//! [Control] | 1 | 00 | 0xA1 | "the time increases" | "the time increases" | "the time increases" | 00 | TNO of last track on the disc | 00 | 00
//! [Control] | 1 | 00 | 0xA2 | "the time increases" | "the time increases" | "the time increases" | 00 | starting point of the leadout | starting point of the leadout | starting point of the leadout

use std::{
    fmt::Display,
    marker::StructuralPartialEq,
    num::NonZeroU8,
    ops::{Deref, DerefMut},
};

use bitflags::bitflags;
use derive_more::Display;

use crate::{
    Frame, TrackNo,
    toc::{Msf, tocentries::Format},
};

/// POINT field identifiers used by READ TOC/PMA format 0b0000 (MMC-3, section 5.23.2)
pub(super) mod b0000 {
    use super::Point;
    /// 0b0000 format POINT identifier for Leadout
    pub(crate) const LEADOUT_TRACK_ID: Point = Point(0xAA);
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
pub(super) mod b0010 {
    use super::Point;
    /// 0b0010 format POINT identifier for the first track number of a session
    pub(crate) const FIRST_TRACK_ID: Point = Point(0xA0);
    /// 0b0010 format POINT identifier for the last track number of a session
    pub(crate) const LAST_TRACK_ID: Point = Point(0xA1);
    /// 0b0010 format POINT identifier for Leadout
    pub(crate) const LEADOUT_TRACK_ID: Point = Point(0xA2);
}

/// A Table of Contents entry.
///
/// # Ordering & Equality
///
/// `TocEntry`s compare equal when *all fields* are equal - full equality.
///
/// `TocEntry`s form a total order *when they are from a consistent set*, which can be validated
/// with [`is_consistent()`][Self::is_consistent]. `PartialOrd` is implemented taking this into
/// consideration and returns `None` when comparing inconsistent entries.
///
/// # TODO #272 Provide functionality for malformed TOCs
/// - There are [well-documented cases][cdcopy-drm02] of deliberately inconsistent multi-session
///   ToCs on commerical CDs.
///
/// [cdcopy-drm02]: https://jhalderm.com/pub/papers/cdcopy-drm02.pdf
#[derive(Debug, Clone, Copy, Hash)]
#[derive_const(PartialEq, Eq)]
pub struct TocEntry {
    /// The session this entry relates to, if known (`NonZeroU8`: session numbers are 1-indexed)
    session: Option<NonZeroU8>,
    /// The ADR (address mode) field.
    adr: u8,
    /// The control code, identifying track type
    control: Control,
    /// Expected to be 00
    tno: u8,
    /// The POINT field: a track number or a special code (e.g. 0xA0..=0xA2, 0xAA).
    point: Point,
    /// The MSF (min, sec, frame) fields.
    msf: Msf,
    /// The "zero" byte of the track descriptor.
    zero: u8,
    /// The PMSF (point min, sec, frame) field: the payload data for POINT.
    pmsf: Msf,
}

impl TocEntry {
    /// Construct a new [`RawTocEntry`] from raw Q sub-channel / READ TOC data.
    ///
    /// Construction is not validated to allow for storage of the exact raw data reponse from real
    /// discs. There was a time when various attempts were made to "copy protect" CDs by providing
    /// deliberately invalid tables of contents which early software was "too clever" to accept.
    #[expect(
        clippy::too_many_arguments,
        reason = "arguments mirror the fields of a raw READ TOC track descriptor one-to-one"
    )]
    pub const fn new(
        session: Option<NonZeroU8>,
        adr: u8,
        control: Control,
        tno: u8,
        point: Point,
        msf: Msf,
        zero: u8,
        pmsf: Msf,
    ) -> Self {
        Self {
            session,
            adr,
            control,
            tno,
            point,
            msf,
            zero,
            pmsf,
        }
    }

    /// The session this entry relates to, if known.
    pub const fn session(&self) -> Option<NonZeroU8> {
        self.session
    }

    /// The ADR (address mode) field of the Q sub-channel.
    pub const fn adr(&self) -> u8 {
        self.adr
    }

    /// The TNO field - expected to be zero
    pub const fn tno(&self) -> u8 {
        self.tno
    }

    /// The POINT field: a track number or a special code (e.g. 0xA0..=0xA2, 0xAA).
    pub const fn point(&self) -> Point {
        self.point
    }

    /// The MSF (min, sec, frame) field.
    pub const fn msf(&self) -> Msf {
        self.msf
    }

    /// The "zero" byte of the track descriptor.
    pub const fn zero(&self) -> u8 {
        self.zero
    }

    /// The PMSF (point min, sec, frame) field: the payload data for POINT.
    pub const fn pmsf(&self) -> Msf {
        self.pmsf
    }

    /// Whether this is from a format b0000 or b0010 request, based upon the presence of a session number
    pub const fn format(&self) -> Format {
        match self.session {
            Some(_) => Format::B0010,
            None => Format::B0000,
        }
    }

    /// Whether this describes an audio track
    pub const fn is_audio_track(&self) -> bool {
        self.point.is_normal() && self.is_audio()
    }

    /// The starting frame, where meaningful
    ///
    /// - `Some(TrackNo)` for Tracks & Leadouts
    /// - `None` for First/Last track info & other
    pub const fn start(&self) -> Option<Frame> {
        use PointKind::*;
        match self.point.kind() {
            Normal(_) | LeadOut => Some(self.pmsf.into()),
            _ => None,
        }
    }

    /// The track number, where meaningful
    ///
    /// - `Some(TrackNo)` for Tracks & First/Last track info
    /// - `None` for Leadouts & other
    pub const fn trackno(&self) -> Option<TrackNo> {
        use PointKind::*;
        match self.point.kind() {
            Normal(trackno) => Some(trackno),
            FirstTrackInfo | LastTrackInfo => {
                let (m, _s, _f) = self.pmsf.as_u8s();
                TrackNo::checked_new(m)
            }
            _ => None,
        }
    }

    /// Is this other TocEntry consistent and potentially from the same CD?
    pub const fn is_consistent(&self, other: &TocEntry) -> bool {
        use PointKind::*;
        use std::cmp::Ordering::*;

        match self.session.cmp(&other.session) {
            Equal => {
                (self.session.is_none() || self.control == other.control)
                    && match (self.point.kind(), other.point.kind()) {
                        (FirstTrackInfo, FirstTrackInfo) => self == other,
                        (FirstTrackInfo, LastTrackInfo) => self.trackno().le(&other.trackno()),
                        (FirstTrackInfo, Normal(_)) => self.trackno().le(&other.trackno()),

                        (LastTrackInfo, FirstTrackInfo) => self.trackno().ge(&other.trackno()),
                        (LastTrackInfo, LastTrackInfo) => self == other,
                        (LastTrackInfo, Normal(_)) => self.trackno().ge(&other.trackno()),

                        (Normal(_), FirstTrackInfo) => self.trackno().ge(&other.trackno()),
                        (Normal(_), LastTrackInfo) => self.trackno().le(&other.trackno()),
                        (Normal(_), Normal(_)) => {
                            self.trackno().cmp(&other.trackno()) == self.start().cmp(&other.start())
                        }
                        (Normal(_), LeadOut) => self.start().lt(&other.start()),

                        (LeadOut, Normal(_)) => self.start().gt(&other.start()),
                        (LeadOut, LeadOut) => self == other,

                        (FirstTrackInfo, LeadOut)
                        | (LastTrackInfo, LeadOut)
                        | (LeadOut, FirstTrackInfo)
                        | (LeadOut, LastTrackInfo)
                        | (Unknown(_), _)
                        | (_, Unknown(_)) => true,
                    }
            }

            session_cmp => match (self.point.kind(), other.point.kind()) {
                (FirstTrackInfo, FirstTrackInfo)
                | (FirstTrackInfo, LastTrackInfo)
                | (FirstTrackInfo, Normal(_))
                | (LastTrackInfo, FirstTrackInfo)
                | (LastTrackInfo, LastTrackInfo)
                | (LastTrackInfo, Normal(_))
                | (Normal(_), FirstTrackInfo)
                | (Normal(_), LastTrackInfo) => self.trackno().cmp(&other.trackno()) == session_cmp,

                (Normal(_), Normal(_)) => {
                    self.trackno().cmp(&other.trackno()) == session_cmp
                        && self.start().cmp(&other.start()) == session_cmp
                }

                (Normal(_), LeadOut) | (LeadOut, Normal(_)) | (LeadOut, LeadOut) => {
                    self.start().cmp(&other.start()) == session_cmp
                }

                (LastTrackInfo, LeadOut)
                | (FirstTrackInfo, LeadOut)
                | (LeadOut, FirstTrackInfo)
                | (LeadOut, LastTrackInfo)
                | (_, Unknown(_))
                | (Unknown(_), _) => true,
            },
        }
    }
}

const impl Ctrl for TocEntry {
    fn control(&self) -> Control {
        self.control
    }
}

const impl Ctrl for &TocEntry {
    fn control(&self) -> Control {
        self.control
    }
}

/// [`TocEntry`]s are ordered as follows:
/// - Session 1 (format b0010)
///     - First track info
///     - Last track info
///     - Track 1
///     - ...
///     - Track n
///     - Leadout
///     - Other info entries
/// - Session 2 (if present)
///     - First track info
///     - Last track info
///     - Track n + 1
///     - ...
///
/// - Where no session information (format b0000)
///     - Track 1
///     - ...
///     - Track n
///     - Leadout
///
/// Tracks which fall into one of the above patterns (any valid ToC from a disc) form a total order.
///
/// Tracks which do not fall into one of the above patterns will return `None` when compared.
/// Likewise, tracks which are recognisably inconsistent will compare `None`, see
/// [`is_consistent()`][TocEntry::is_consistent] for details.
///  
/// # Note
/// The above ordering is a conscious decision to form a logical approach within this crate as the
/// relevant specs disagree on the order:
/// - redbook spec only covers single-session discs. Table 15 shows the physical ordering on disc as
///   by point (Track 1 ... Track 99, First track info (0xA0), Last track info (0xA1), Leadout
///   (0xAA))
/// - MMC spec provides no specifics for format b0000 and states for format b0010: "The TOC data
///   within a session is arranged in the order of Q Sub-channel POINT field value of A0h - AFh,
///   Track Numbers, B0h, BFh"
impl PartialOrd for TocEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        ((self.format() == other.format()) && self.is_consistent(other)).then(|| {
            self.session
                .cmp(&other.session)
                .then_with(|| self.point.cmp(&other.point))
        })
    }
}

/// Q Sub-Channel control flags, as per table 222 of MMC-3 draft (section 5.22.2) / §17.5 of the redbook
///
/// # Interpretation
/// | Value |  | Definition |
/// |------:|--|:-----------|
/// | 00x0b |  | 2 audio channels without pre-emphasis |
/// | 00x1b |  | 2 audio channels with pre-emphasis of 50/15 µs |
/// | 10x0b |  | other audio without pre-emphasis (reserved in CD-R/RW) |
/// | 10x1b |  | other audio with pre-emphasis of 50/15 µs (reserved in CD-R/RW) |
/// | 01x0b |  | Data track, recorded uninterrupted |
/// | 01x1b |  | Data track, recorded incremental |
/// | 11xxb |  | Reserved |
/// | xx0xb |  | digital copy prohibited |
/// | xx1xb |  | digital copy permitted |
#[derive(Debug, Clone, Copy, Hash, Default)]
#[derive_const(PartialEq, Eq, PartialOrd, Ord)]
pub struct Control(u8);

bitflags! {
        impl Control: u8 {
        /// pre-emphasis of 50/15 µs
        const PRE_EMPHASIS = 0b0001;
        /// digital copy-permitted
        const COPY_PERMITTED = 0b0010;
        /// data track
        const DATA_TRACK = 0b0100;
        /// non-stereo audio
        /// (never used commerically, ignored as a likely candidate for "copy-protection" breakage)
        const NON_STEREO_AUDIO = 0b1000;
    }
}

impl Display for Control {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bitflags::parser::to_writer_strict(self, f)
    }
}

/// Whether an entry belongs to an audio or a data track, as indicated by the
/// [`Control::DATA_TRACK`] bit of its [`Control`] code.
///
/// Returned by [`Ctrl::kind`]. Prefer `match`ing on this over branching on the
/// [`is_audio`][Ctrl::is_audio] / [`is_data`][Ctrl::is_data] booleans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Display)]
pub enum TrackKind {
    /// An audio track: the [`Control::DATA_TRACK`] bit is not set
    Audio,
    /// A data track: the [`Control::DATA_TRACK`] bit is set
    Data,
}

/// Contains a `Control` bitfield which can be queried
pub const trait Ctrl {
    /// obtain the relevant Control bitfield
    fn control(&self) -> Control;

    /// whether this is an audio or a data track
    fn track_kind(&self) -> TrackKind {
        match self.control().contains(Control::DATA_TRACK) {
            true => TrackKind::Data,
            false => TrackKind::Audio,
        }
    }

    /// represents a data track
    fn is_data(&self) -> bool {
        matches!(self.track_kind(), TrackKind::Data)
    }

    /// represents an audio track
    fn is_audio(&self) -> bool {
        matches!(self.track_kind(), TrackKind::Audio)
    }
}

impl Ctrl for Control {
    fn control(&self) -> Control {
        *self
    }
}

impl super::tocentries::Format {
    /// The marker [`Point`] for a leadout entry
    pub const fn leadout(&self) -> Point {
        match self {
            Self::B0000 => b0000::LEADOUT_TRACK_ID,
            Self::B0010 => b0010::LEADOUT_TRACK_ID,
        }
    }

    /// The marker [`Point`] for a first track info entry
    pub const fn first_track_info(&self) -> Option<Point> {
        match self {
            Self::B0000 => None,
            Self::B0010 => Some(b0010::FIRST_TRACK_ID),
        }
    }

    /// The marker [`Point`] for a last track info entry
    pub const fn last_track_info(&self) -> Option<Point> {
        match self {
            Self::B0000 => None,
            Self::B0010 => Some(b0010::LAST_TRACK_ID),
        }
    }
}

/// A raw POINT field value from a TOC track descriptor (Q sub-channel / READ TOC), exactly as read
/// from the disc.
///
/// Any `u8` is a valid `Point`: POINT values include "normal" track numbers (1..=99, see
/// [`TrackNo`]) as well as "special" codes such as the lead-out ([`b0000::LEADOUT_TRACK_ID`],
/// [`b0010::LEADOUT_TRACK_ID`]) or the first/last track info of a session
/// ([`b0010::FIRST_TRACK_ID`], [`b0010::LAST_TRACK_ID`]). Use [`is_normal()`][Self::is_normal],
/// [`is_leadin()`][Self::is_leadin], [`is_info()`][Self::is_info], [`info_kind()`][Self::info_kind]
/// or [`kind()`][Self::kind] for classification.
///
/// # Notes
/// - This is the "lazy" counterpart to the fully-encapsulated [`TrackNo`]: construction is via
///   `Point(n)` / `From<u8>` for simplicity, `Deref` & `DerefMut` are implemented with `Target =
///   u8`, and `repr(transparent)` so a `Point` can be used interchangeably with a `u8` in both rust
///   and ffi code.
/// - Use [`cast()`][Self::cast] when converting to other integers
/// - `PartialEq` & `PartialOrd` are deliberately not implemented between `Point` & `u8` to ensure
///   comparisons don't inadvertently compare a Point with something semantically different
#[expect(clippy::derived_hash_with_manual_eq, reason = "manual const impl")]
#[derive(Debug, Clone, Copy, Hash, Default)]
#[repr(transparent)]
pub struct Point(pub(crate) u8);

impl Point {
    /// A `0x00` point value (sometimes provided as a filler entry for "copy protection")
    pub const ZERO: Self = Self(0);

    /// Whether this is a "normal" track number, i.e. convertible to a [`TrackNo`] (1..=99)
    pub const fn is_normal(&self) -> bool {
        TrackNo::checked_new(self.0).is_some()
    }

    /// Whether this is a lead-in/lead-out POINT code: [`b0000::LEADOUT_TRACK_ID`] (0xAA) or
    /// [`b0010::LEADOUT_TRACK_ID`] (0xA2).
    ///
    /// # Notes
    /// - The value depends on the READ TOC format (0b0000 vs 0b0010); the two are deliberately
    ///   not distinguished here. Format 0b0011 (PMA, CD-R/CD-RW only) is a non-goal for this
    ///   audio-focussed crate.
    pub const fn is_leadout(&self) -> bool {
        self.0 == b0000::LEADOUT_TRACK_ID.0 || self.0 == b0010::LEADOUT_TRACK_ID.0
    }

    /// The kind of this POINT value
    pub const fn kind(&self) -> PointKind {
        use PointKind::*;

        match self.0 {
            _ if self.is_leadout() => LeadOut,
            p if p == b0010::FIRST_TRACK_ID.0 => FirstTrackInfo,
            p if p == b0010::LAST_TRACK_ID.0 => LastTrackInfo,
            p if let Some(trackno) = TrackNo::checked_new(p) => Normal(trackno),
            _ => Unknown(self.0),
        }
    }

    /// Cast to another integer type (except i8)
    pub const fn cast<N>(self) -> N
    where
        N: [const] From<u8>,
    {
        N::from(self.0)
    }
}

// ==========================================
// Point - const comparison & conversion ops
// ==========================================

/// `Point`s compare in the following order:
/// - First track info (0xA0)
/// - Last track info (0xA1)
/// - Track 1 ... Track 99
/// - Lead out (0xA2 / 0xAA) (both forms compare equal)
/// - Others in numerical order
const impl Ord for Point {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.kind().cmp(&other.kind())
    }
}

const impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

const impl Eq for Point {}

const impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl StructuralPartialEq for Point {}

const impl Deref for Point {
    type Target = u8;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

const impl DerefMut for Point {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "point: {n:#04X}", n = self.0)
    }
}

const impl From<u8> for Point {
    fn from(n: u8) -> Self {
        Point(n)
    }
}

/// The kind of a raw [`Point`] value in a TOC track descriptor.
///
/// Returned by [`Point::kind`]. Extensible in future, e.g. with ADR 5 (recordable disc)
/// related values.
///
/// Ordering gives ordering for Point & therefore also TocEntry
#[derive(Debug, Clone, Copy, Display, Hash)]
#[derive_const(PartialEq, Eq, PartialOrd, Ord)]
pub enum PointKind {
    /// The first track number of a session: [`b0010::FIRST_TRACK_ID`] (0xA0)
    FirstTrackInfo,
    /// The last track number of a session: [`b0010::LAST_TRACK_ID`] (0xA1)
    LastTrackInfo,
    /// A "normal" track number, i.e. 1..=[`TrackNo::MAX`]
    Normal(TrackNo),
    /// The lead-in/lead-out POINT code: [`b0000::LEADOUT_TRACK_ID`] (0xAA) or
    /// [`b0010::LEADOUT_TRACK_ID`] (0xA2), not distinguished
    LeadOut,
    /// Any other, unrecognised POINT value
    Unknown(u8),
}

#[cfg(test)]
#[expect(clippy::arbitrary_source_item_ordering, reason = "order by point cmp")]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::cmp::Ordering::*;

    const ONE_FIRSTTRACK: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(1).unwrap()),
        1,
        Control::empty(),
        0,
        Format::B0010.first_track_info().unwrap(),
        Msf::ZERO,
        0,
        Msf::new(15, 0, 0),
    );

    const ONE_LASTTRACK: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(1).unwrap()),
        1,
        Control::empty(),
        0,
        Format::B0010.last_track_info().unwrap(),
        Msf::ZERO,
        0,
        Msf::new(13, 0, 0),
    );

    const ONE_14: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(1).unwrap()),
        1,
        Control::empty(),
        0,
        Point(14),
        Msf::ZERO,
        0,
        Msf::new(43, 0, 0),
    );

    const ONE_LEADOUT: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(1).unwrap()),
        1,
        Control::empty(),
        0,
        Format::B0010.leadout(),
        Msf::ZERO,
        0,
        Msf::new(40, 0, 0),
    );

    const TWO_14: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(2).unwrap()),
        1,
        Control::DATA_TRACK,
        0,
        Point(14),
        Msf::ZERO,
        0,
        Msf::new(43, 0, 0),
    );

    #[test]
    fn session1_leadout_ordered_before_session2_track() {
        let leadout = ONE_LEADOUT;
        let track = TWO_14;
        let session_cmp = track.session.cmp(&leadout.session);
        dbg!(session_cmp);
        dbg!(track.start().cmp(&leadout.start()));
        dbg!(track.start().cmp(&leadout.start()) == session_cmp);
        dbg!(track.is_consistent(&leadout));
        assert_eq!(track.partial_cmp(&leadout), Some(Greater));
    }

    #[rstest]
    #[case(ONE_FIRSTTRACK, ONE_14)]
    #[case(ONE_FIRSTTRACK, ONE_LASTTRACK)]
    #[case(ONE_LASTTRACK, ONE_14)]
    fn not_a_total_order(#[case] left: TocEntry, #[case] right: TocEntry) {
        assert_eq!(left.partial_cmp(&right), None);
    }
}

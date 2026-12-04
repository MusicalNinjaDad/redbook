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

use std::num::NonZeroU8;

use crate::{
    Frame, TrackNo,
    toc::{
        Msf, Point,
        control::{Control, Ctrl},
        tocentries::Format,
    },
};

/// A Table of Contents entry.
///
/// # Ordering & Equality
///
/// `TocEntry`s compare equal when *all fields* are equal - full equality.
///
/// `TocEntry`s for a total order *when they are from a consistent set*. `PartialOrd` is implemented
/// in two stages.
/// - Firstly by `session` (equal `session`s also require equal `control`s)
/// - `point`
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
            Some(n) => Format::B0010(n.into()),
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
        use super::PointKind::*;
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
        use super::PointKind::*;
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
        use crate::toc::PointKind::*;
        use std::cmp::Ordering::*;

        match self.session.cmp(&other.session) {
            Equal => {
                self.control == other.control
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
///
/// # TODO tests & examples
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
        use crate::toc::PointKind::*;
        use Format::*;
        use std::cmp::Ordering::*;

        let Self {
            session,
            adr: _,
            control,
            tno: _,
            point,
            msf: _,
            zero: _,
            pmsf,
        } = self;

        match (self.format(), other.format()) {
            (B0000, B0000) => match (point.cmp(&other.point), pmsf.cmp(&other.pmsf)) {
                (Less, Less) => Some(Less),
                (Equal, Equal) => Some(Equal),
                (Greater, Greater) => Some(Greater),
                _ => None,
            },
            (B0010(_), B0010(_)) => {
                if self.is_consistent(other) {
                    Some(
                        session
                            .cmp(&other.session)
                            .then_with(|| point.cmp(&other.point)),
                    )
                } else {
                    None
                }
            }
            _ => None,
        }
    }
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
        Point(0xA0),
        Msf::ZERO,
        0,
        Msf::new(15, 0, 0),
    );

    const ONE_LASTTRACK: TocEntry = TocEntry::new(
        Some(NonZeroU8::new(1).unwrap()),
        1,
        Control::empty(),
        0,
        Point(0xA1),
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
        Point(0xA2),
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

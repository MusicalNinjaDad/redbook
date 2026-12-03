//! Provides the types for individual TOC entries

use std::num::NonZeroU8;

use crate::{
    Frame, TrackNo,
    toc::{
        Msf, Point, PointKind,
        control::{Control, Ctrl},
        tocentries::Format,
    },
};

/// A raw, not-yet-classified TOC entry: the fields of a Q sub-channel / READ TOC track descriptor,
/// exactly as read from the disc.
///
/// Classify into a higher-level [`TocEntry`] via `Option::<TocEntry>::from(raw)` — `None` means the
/// entry is recognizably a track / lead-out / track-info entry but invalid.
///
/// For finer-grained control use [`RawTocEntry::kind`] to determine the entry kind, then the
/// individual `TryFrom<RawTocEntry>` impls ([`TrackEntry`], [`LeadoutEntry`], [`InfoEntry`]) to
/// extract the classified payload.
///
/// The relevant definitions are:
///
/// #### READ_TOC format 0010b (detailled TOC, multi-session)
///
/// CTRL   ADR | TNO | POINT | MIN | SEC | FRAME | ZERO | PMIN | PSEC | PFRAME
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TocEntry {
    /// The session this entry relates to, if known (`NonZeroU8`: session numbers are 1-indexed)
    session: Option<NonZeroU8>,
    /// The ADR (address mode) field of the Q sub-channel.
    adr: u8,
    /// The control code, identifying track type
    control: Control,
    /// The track number this entry relates to (TNO field).
    tno: u8,
    /// The POINT field: a track number or a special code (e.g. 0xA0..=0xA2, 0xAA).
    point: Point,
    /// The MSF (min, sec, frame) field.
    msf: Msf,
    /// The "zero" byte of the track descriptor.
    zero: u8,
    /// The PMSF (point min, sec, frame) field: the payload data for POINT.
    pmsf: Msf,
}

impl TocEntry {
    /// Construct a new [`RawTocEntry`] from raw Q sub-channel / READ TOC data.
    ///
    /// As this is a raw, not-yet-classified entry there is nothing to validate; session validity is
    /// enforced at compile time via `Option<NonZeroU8>`.
    #[expect(
        clippy::too_many_arguments,
        reason = "arguments mirror the fields of a raw READ TOC track descriptor one-to-one"
    )]
    pub fn new(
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
    pub fn session(&self) -> Option<NonZeroU8> {
        self.session
    }

    /// The ADR (address mode) field of the Q sub-channel.
    pub fn adr(&self) -> u8 {
        self.adr
    }

    /// The track number this entry relates to (TNO field).
    pub fn tno(&self) -> u8 {
        self.tno
    }

    /// The POINT field: a track number or a special code (e.g. 0xA0..=0xA2, 0xAA).
    pub fn point(&self) -> Point {
        self.point
    }

    /// The MSF (min, sec, frame) field.
    pub fn msf(&self) -> Msf {
        self.msf
    }

    /// The "zero" byte of the track descriptor.
    pub fn zero(&self) -> u8 {
        self.zero
    }

    /// The PMSF (point min, sec, frame) field: the payload data for POINT.
    pub fn pmsf(&self) -> Msf {
        self.pmsf
    }

    /// Whether this is from a format b0000 or b0010 request, based upon the presence of a session number
    pub fn format(&self) -> Format {
        match self.session {
            Some(n) => Format::B0010(n.into()),
            None => Format::B0000,
        }
    }

    /// Whether this describes an audio track
    pub fn is_audio_track(&self) -> bool {
        self.point.is_normal() && self.is_audio()
    }

    /// The starting frame, where meaningful
    ///
    /// - `Some(TrackNo)` for Tracks & Leadouts
    /// - `None` for First/Last track info & other
    pub fn start(&self) -> Option<Frame> {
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
    pub fn trackno(&self) -> Option<TrackNo> {
        use super::PointKind::*;
        match self.point.kind() {
            Normal(_) | FirstTrackInfo | LastTrackInfo => self.point.try_into().ok(),
            _ => None,
        }
    }
}

impl Ctrl for TocEntry {
    fn control(&self) -> Control {
        self.control
    }
}

impl Ctrl for &TocEntry {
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
            (B0010(_), B0010(_)) => match (
                session.cmp(&other.session),
                point.cmp(&other.point),
                pmsf.cmp(&other.pmsf),
            ) {
                (Less, Less, Less) => Some(Less),
                (Equal, Equal, Equal) if control == &other.control => Some(Equal),
                (Greater, Greater, Greater) => Some(Greater),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::{convert::CheckedCastFromInt, num::NonZeroUsize};

    use rstest::rstest;

    use crate::toc::{LEADIN, tocentries::Format::*};

    #[test]
    fn track_entry_new_stores_all_fields() {
        let entry = TrackEntry::new(
            TrackNo::strict_new(1),
            LEADIN,
            Control::default(),
            Some(NonZeroU8::MIN),
        );
        assert_eq!(
            (entry.trackno(), entry.start(), entry.session()),
            (TrackNo::strict_new(1), LEADIN, Some(NonZeroU8::MIN))
        );

        // start is deliberately not validated against the lead-in: copy-protected discs (e.g.
        // Cactus Data Shield, Key2Audio) store track starts within the lead-in
        let entry = TrackEntry::new(
            TrackNo::strict_new(1),
            Frame::strict_new(149_u32),
            Control::default(),
            None,
        );
        assert_eq!(entry.start(), Frame::strict_new(149_u32));
    }

    #[test]
    fn leadout_entry_new_stores_all_fields() {
        // start is deliberately not validated against the lead-in (copy-protected discs)
        let entry = LeadoutEntry::new(LEADIN, Control::default(), None);
        assert_eq!(
            (entry.start(), entry.control(), entry.session()),
            (LEADIN, Control::default(), None)
        );
    }

    #[test]
    fn info_entry_new_stores_all_fields() {
        let entry = InfoEntry::new(
            NonZeroU8::MIN,
            TrackNo::strict_new(1),
            Control::default(),
            FirstLast::First,
        );
        assert_eq!(
            (entry.session(), entry.trackno(), entry.info_type()),
            (NonZeroU8::MIN, TrackNo::strict_new(1), FirstLast::First)
        );
    }

    #[test]
    fn raw_toc_entry_new_stores_all_fields() {
        let msf = Msf::new(0, 2, 0);
        let pmsf = Msf::new(1, 2, 3);
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            2,
            Point(3),
            msf,
            0,
            pmsf,
        );
        assert_eq!(
            (
                raw.session(),
                raw.adr(),
                raw.control(),
                raw.tno(),
                raw.point(),
                raw.msf(),
                raw.zero(),
                raw.pmsf()
            ),
            (
                Some(NonZeroU8::MIN),
                1,
                Control::default(),
                2,
                Point(3),
                msf,
                0,
                pmsf
            )
        );
    }

    #[test]
    fn raw_entries_classify_via_validating_constructors() {
        let msf = Msf::new(0, 2, 0x21);
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(1), msf, 0, msf);
        let entry = Option::<TocEntry>::from(raw).unwrap();
        assert!(matches!(entry, TocEntry::Track(_)));
        assert_eq!(entry.trackno(), Some(TrackNo::strict_new(1)));
        assert_eq!(entry.start(), Some(Frame::from(msf)));

        // a track start within the lead-in (as stored by copy-protected discs) must still classify
        // as a track rather than failing
        let msf = Msf::new(0, 0, 5);
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(1), msf, 0, msf);
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::Track(_))
        ));
    }

    #[test]
    fn unmodelled_raw_entry_points_become_unknown() {
        let msf = Msf::new(0, 2, 0);
        // a point which is not a normal track number / special code is valid but unmodelled
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(0xB0), msf, 0, msf);
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::Unknown(_))
        ));
    }

    #[test]
    fn invalid_track_info_entries_are_rejected_not_unknown() {
        let msf = Msf::new(0, 2, 0);
        // A0 point without session info is recognizably a track-info entry, but invalid
        let raw = TocEntry::new(
            None,
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        assert_eq!(Option::<TocEntry>::from(raw), None);
        // A0 point with a non-normal track number in PMIN is likewise invalid
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(0xAA, 0, 0),
        );
        assert_eq!(Option::<TocEntry>::from(raw), None);
    }

    #[rstest]
    #[case(Point(1), Control::default(), TocEntryKind::Track)]
    #[case(Point(99), Control::default(), TocEntryKind::Track)]
    #[case(
        Point(1),
        Control::from_bits_truncate(Control::DATA_TRACK.bits()),
        TocEntryKind::Track
    )]
    #[case(B0000.leadout(), Control::default(), TocEntryKind::Leadout)]
    #[case(B0010(NonZeroUsize::MIN).leadout(), Control::default(), TocEntryKind::Leadout)]
    #[case(
        B0000.leadout(),
        Control::from_bits_truncate(Control::DATA_TRACK.bits()),
        TocEntryKind::Leadout
    )]
    #[case(
        B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
        Control::default(),
        TocEntryKind::FirstTrackInfo
    )]
    #[case(B0010(NonZeroUsize::MIN).last_track_info().unwrap(), Control::default(), TocEntryKind::LastTrackInfo)]
    #[case(
        B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
        Control::from_bits_truncate(Control::DATA_TRACK.bits()),
        TocEntryKind::FirstTrackInfo
    )]
    #[case(
        B0010(NonZeroUsize::MIN).last_track_info().unwrap(),
        Control::from_bits_truncate(Control::DATA_TRACK.bits()),
        TocEntryKind::LastTrackInfo
    )]
    #[case(Point(0xB0), Control::default(), TocEntryKind::Unknown)]
    // ADR != 1 is always Unknown
    #[case(Point(1), Control::default(), TocEntryKind::Unknown)]
    fn raw_toc_entry_kind_classifies_by_point_and_control(
        #[case] point: Point,
        #[case] control: Control,
        #[case] expected: TocEntryKind,
    ) {
        let msf = Msf::new(0, 2, 0);
        let adr = if expected == TocEntryKind::Unknown && point.is_normal() && point != Point(0xB0)
        {
            0 // force ADR != 1 for the "ADR != 1" case
        } else {
            1
        };
        let raw = TocEntry::new(None, adr, control, 0, point, msf, 0, msf);
        assert_eq!(raw.kind(), expected);
    }

    #[test]
    fn try_from_raw_for_track_entry_succeeds_for_normal_point() {
        let msf = Msf::new(0, 2, 0x21);
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(3), msf, 0, msf);
        let entry = TrackEntry::try_from(raw).unwrap();
        assert_eq!(entry.trackno(), TrackNo::strict_new(3));
        assert_eq!(entry.start(), Frame::from(msf));
    }

    #[test]
    fn try_from_raw_for_track_entry_fails_for_non_track_points() {
        let msf = Msf::new(0, 2, 0);
        // leadout point
        let raw = TocEntry::new(None, 1, Control::default(), 0, B0000.leadout(), msf, 0, msf);
        assert!(TrackEntry::try_from(raw).is_err());
        // info point
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        assert!(TrackEntry::try_from(raw).is_err());
        // ADR != 1
        let raw = TocEntry::new(None, 0, Control::default(), 0, Point(1), msf, 0, msf);
        assert!(TrackEntry::try_from(raw).is_err());
    }

    #[test]
    fn try_from_raw_for_leadout_entry_succeeds_for_leadout_points() {
        let msf = Msf::new(0, 2, 0);
        for point in [B0000.leadout(), B0010(NonZeroUsize::MIN).leadout()] {
            let raw = TocEntry::new(None, 1, Control::default(), 0, point, msf, 0, msf);
            let entry = LeadoutEntry::try_from(raw).unwrap();
            assert_eq!(entry.start(), Frame::from(msf));
        }
    }

    #[test]
    fn try_from_raw_for_leadout_entry_fails_for_non_leadout_points() {
        let msf = Msf::new(0, 2, 0);
        // normal track point
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(1), msf, 0, msf);
        assert!(LeadoutEntry::try_from(raw).is_err());
        // ADR != 1
        let raw = TocEntry::new(None, 0, Control::default(), 0, B0000.leadout(), msf, 0, msf);
        assert!(LeadoutEntry::try_from(raw).is_err());
    }

    #[test]
    fn try_from_raw_for_info_entry_succeeds_for_valid_a0_a1() {
        let msf = Msf::new(0, 2, 0);
        // FIRST_TRACK_ID with valid session and normal track in PMIN
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        let entry = InfoEntry::try_from(raw).unwrap();
        assert_eq!(entry.info_type(), FirstLast::First);
        assert_eq!(entry.trackno(), TrackNo::strict_new(1));
        assert_eq!(entry.session(), NonZeroU8::MIN);

        // LAST_TRACK_ID
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).last_track_info().unwrap(),
            msf,
            0,
            Msf::new(5, 0, 0),
        );
        let entry = InfoEntry::try_from(raw).unwrap();
        assert_eq!(entry.info_type(), FirstLast::Last);
        assert_eq!(entry.trackno(), TrackNo::strict_new(5));
    }

    #[test]
    fn try_from_raw_for_info_entry_fails_for_invalid() {
        let msf = Msf::new(0, 2, 0);
        // no session
        let raw = TocEntry::new(
            None,
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        assert!(InfoEntry::try_from(raw).is_err());
        // non-normal track in PMIN
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(0xAA, 0, 0),
        );
        assert!(InfoEntry::try_from(raw).is_err());
        // not an info point
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(1), msf, 0, msf);
        assert!(InfoEntry::try_from(raw).is_err());
    }

    #[test]
    fn from_raw_glues_kind_and_tryfrom_back_together() {
        let msf = Msf::new(0, 2, 0x21);

        // track
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(1), msf, 0, msf);
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::Track(_))
        ));

        // leadout (b0000)
        let raw = TocEntry::new(None, 1, Control::default(), 0, B0000.leadout(), msf, 0, msf);
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::Leadout(_))
        ));

        // info
        let raw = TocEntry::new(
            Some(NonZeroU8::MIN),
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::TrackInfo(_))
        ));

        // unknown
        let raw = TocEntry::new(None, 1, Control::default(), 0, Point(0xB0), msf, 0, msf);
        assert!(matches!(
            Option::<TocEntry>::from(raw),
            Some(TocEntry::Unknown(_))
        ));

        // invalid info (no session) → None
        let raw = TocEntry::new(
            None,
            1,
            Control::default(),
            0,
            B0010(NonZeroUsize::MIN).first_track_info().unwrap(),
            msf,
            0,
            Msf::new(1, 0, 0),
        );
        assert_eq!(Option::<TocEntry>::from(raw), None);
    }

    #[rstest]
    #[case(0_u8, None)]
    #[case(1_u8, Some(TrackNo::strict_new(1)))]
    #[case(42_u8, Some(TrackNo::strict_new(42)))]
    #[case(99_u8, Some(TrackNo::MAX))]
    #[case(100_u8, None)]
    #[case(0xAA_u8, None)]
    // wider integers are accepted via checked cast, rejected if they do not fit in a u8
    #[case(1_u16, Some(TrackNo::strict_new(1)))]
    #[case(99_u32, Some(TrackNo::strict_new(99)))]
    #[case(100_u16, None)]
    #[case(256_u16, None)]
    #[case(u16::MAX, None)]
    #[case(-1_i32, None)]
    fn new_only_accepts_valid_track_numbers<T>(#[case] value: T, #[case] expected: Option<TrackNo>)
    where
        u8: CheckedCastFromInt<T>,
    {
        assert_eq!(TrackNo::checked_new(value), expected);
    }

    #[test]
    fn strict_and_saturating_new_behave() {
        assert_eq!(TrackNo::strict_new(99_u8), TrackNo::MAX);
        assert_eq!(TrackNo::saturating_new(0_u8), TrackNo::strict_new(1));
        assert_eq!(TrackNo::saturating_new(100_u8), TrackNo::MAX);
        assert_eq!(TrackNo::saturating_new(256_u16), TrackNo::MAX);
        assert_eq!(TrackNo::saturating_new(-1_i32), TrackNo::strict_new(1));
    }
}

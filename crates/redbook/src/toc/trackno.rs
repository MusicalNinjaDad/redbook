//! Provides [`TrackNo`], a semantically validated track number, and the supporting [`Point`] for
//! the related multi-use field in TOC entries.

use std::{
    convert::{BoundedCastFromInt, CheckedCastFromInt},
    error::Error,
    fmt::{self, Display},
    marker::StructuralPartialEq,
    num::NonZeroU8,
};

use crate::error::RedbookError;

use super::tocentry::Point;

/// A valid track number: always within 1..=[`TrackNo::MAX`] (1..=99).
///
/// # Notes
/// - Track numbers are stored on physical discs in a single byte; redbook defines the valid
///   range as 1..=99
/// - The invariant is upheld by the type itself: the field is private and stores a
///   [`NonZeroU8`] (so 0 is unrepresentable), and every constructor validates against
///   [`TrackNo::MAX`]. "Special" POINT values (0xA0..=0xA2, 0xAA, ...) are not track numbers:
///   they are [`Point`]s and cannot be constructed as a `TrackNo` at all
/// - Encapsulation is consistent with [`Frame`] & [`frame::ByteSize`]: `Deref` & `DerefMut` are
///   deliberately not implemented; use [`cast()`][Self::cast] & friends to convert to a
///   primitive integer
///
/// # Construction & conversion
/// - [`new()`][Self::new] (validating, returns `Option`), [`strict_new()`][Self::strict_new]
///   (panicking) and [`saturating_new()`][Self::saturating_new] are generic over any integer
///   type, as are [`cast()`][Self::cast], [`checked_cast()`][Self::checked_cast],
///   [`saturating_cast()`][Self::saturating_cast] & [`strict_cast()`][Self::strict_cast]
///
/// # Arithmetic operations
/// - `+`, `-`, etc. are deliberately not implemented for `TrackNo`. If arithmetic is needed,
///   `cast()` to a primitive integer first and construct the result via `new()` & friends.
///
/// # Equality & Ordering
/// - `PartialEq` & `PartialOrd` are deliberately not implemented between `TrackNo` & `u8` to ensure
///   comparisons don't inadvertently compare a TrackNo with something semantically different
///
/// # Pattern matching
/// - [`TrackNo`] implements [`StructuralPartialEq`], so constants such as [`TrackNo::MAX`] can
///   be used directly as `match` arms
///
/// # Examples
/// ```
/// use redbook::TrackNo;
///
/// assert_eq!(TrackNo::new(7_u16), Ok(TrackNo::strict_new(7)));
/// assert!(TrackNo::new(0_u8).is_err());
/// assert!(TrackNo::new(100_u8).is_err());
/// assert!(TrackNo::new(256_u16).is_err());
/// assert_eq!(TrackNo::MAX.cast::<u8>(), 99);
/// ```
#[expect(clippy::derived_hash_with_manual_eq, reason = "manual const impl")]
#[derive(Debug, Clone, Copy, Hash)]
pub struct TrackNo(NonZeroU8);

impl TrackNo {
    /// The maximum track number: track 99
    ///
    /// Redbook defines the valid range for track numbers as 1..=99
    pub const MAX: Self = Self(NonZeroU8::new(99).unwrap());

    /// Creates a new `TrackNo` from any integer type, returning [`InvalidTrackNo`] (carrying the
    /// offending value) if the value does not fit in a `u8` (track numbers are stored on disc in
    /// a single byte) or is outside 1..=[`Self::MAX`].
    ///
    /// # Note
    /// - For const contexts use [`Self::checked_new`]
    /// - For a panicking constructor use [`Self::strict_new`]
    /// - For a saturating constructor use [`Self::saturating_new`]
    pub fn new<N>(value: N) -> Result<Self, InvalidTrackNo>
    where
        u8: TryFrom<N>,
        i128: From<N>,
        N: Copy,
    {
        u8::try_from(value)
            .ok()
            .and_then(Self::from_u8)
            .and_then(Self::validate)
            .ok_or_else(|| InvalidTrackNo::new(value))
    }

    /// Creates a new `TrackNo` from any integer type, returning `None` if the value does not
    /// fit in a `u8` (track numbers are stored on disc in a single byte) or is outside
    /// 1..=[`Self::MAX`].
    ///
    /// # Note
    /// - For a `Result`-returning constructor use [`Self::new`]
    /// - For a panicking constructor use [`Self::strict_new`] directly, not `Self::checked_new(...).unwrap()`
    /// - For a saturating constructor use [`Self::saturating_new`]
    pub const fn checked_new<N>(value: N) -> Option<Self>
    where
        u8: [const] CheckedCastFromInt<N>,
    {
        Self::from_u8(u8::checked_cast_from(value)?).and_then(Self::validate)
    }

    /// Creates a new `TrackNo` from any integer type, panicking if the value is not a valid
    /// track number.
    ///
    /// # Note
    /// - For a non-panicking constructor use [`Self::new`] or [`Self::saturating_new`]
    ///
    /// # Panics
    /// ## Overflow behavior
    /// This function will always panic on overflow, regardless of whether overflow checks are enabled.
    ///
    /// ## Semantic behaviour
    /// This function will panic if the value is 0 or above [`Self::MAX`].
    pub const fn strict_new<N>(value: N) -> Self
    where
        u8: [const] CheckedCastFromInt<N>,
    {
        match Self::from_u8(u8::strict_cast_from(value)) {
            Some(track_no) => track_no.assert_valid(),
            None => panic!("invalid track number: must be within 1..=99"),
        }
    }

    /// Creates a new `TrackNo` from any integer type, saturating at the boundaries of the valid
    /// range: values below 1 become track 1, values above [`Self::MAX`] become [`Self::MAX`].
    ///
    /// # Note
    /// - For a validating constructor use [`Self::new`] or for a panicking constructor
    ///   use [`Self::strict_new`]
    pub const fn saturating_new<N>(value: N) -> Self
    where
        u8: [const] BoundedCastFromInt<N>,
    {
        // Cannot panic: saturating_cast_from(value).max(1) is always >= 1
        Self::from_u8(u8::saturating_cast_from(value).max(1))
            .unwrap()
            .saturate()
    }

    /// Returns the underlying `u8` representation.
    ///
    /// For clarity it is recommended to use [`Self::cast`] even when casting to `u8`.
    const fn into_inner(self) -> u8 {
        self.0.get()
    }

    /// Constructs from a `u8`, returning `None` for 0 (track numbers are non-zero).
    const fn from_u8(inner: u8) -> Option<Self> {
        NonZeroU8::new(inner).map(Self)
    }

    /// Casts to any integer type which the inner representation allows without risk.
    pub const fn cast<N>(self) -> N
    where
        N: [const] From<u8>,
    {
        N::from(self.into_inner())
    }

    /// Casts to any integer type returning `None` on overflow.
    pub const fn checked_cast<N>(self) -> Option<N>
    where
        N: [const] CheckedCastFromInt<u8>,
    {
        N::checked_cast_from(self.into_inner())
    }

    /// Casts to any integer type saturating on overflow.
    pub const fn saturating_cast<N>(self) -> N
    where
        N: [const] BoundedCastFromInt<u8>,
    {
        N::saturating_cast_from(self.into_inner())
    }

    /// Casts to any integer type panicking on overflow.
    pub const fn strict_cast<N>(self) -> N
    where
        N: [const] CheckedCastFromInt<u8>,
    {
        N::strict_cast_from(self.into_inner())
    }

    /// Validates `self` is within the valid range (always true: the invariant is upheld by the
    /// private [`NonZeroU8`] field & the validating constructors)
    const fn is_valid(&self) -> bool {
        self.0.get() <= Self::MAX.0.get()
    }

    /// Validates `self` and returns `None` if invalid.
    ///
    /// Private as no-one else should be able to construct an invalid TrackNo
    const fn validate(self) -> Option<Self> {
        self.is_valid().then_some(self)
    }

    /// Validates `self`, panicking if invalid
    ///
    /// # Panics
    /// Panics if `self` is above [`Self::MAX`].
    const fn assert_valid(self) -> Self {
        assert!(self.is_valid(), "semantic overflow");
        self
    }

    /// Replaces invalid values with [`Self::MAX`]. No need to saturate at 0 as this is covered
    /// by the internal representation.
    const fn saturate(self) -> Self {
        match self.is_valid() {
            true => self,
            false => Self::MAX,
        }
    }
}

// ==========================================
// TrackNo - const comparison & conversion ops
// ==========================================

const impl Ord for TrackNo {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.into_inner().cmp(&other.into_inner())
    }
}

const impl PartialOrd for TrackNo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

const impl Eq for TrackNo {}

const impl PartialEq for TrackNo {
    fn eq(&self, other: &Self) -> bool {
        self.into_inner() == other.into_inner()
    }
}

impl StructuralPartialEq for TrackNo {}

impl TryFrom<Point> for TrackNo {
    type Error = InvalidTrackNo;

    fn try_from(point: Point) -> Result<Self, Self::Error> {
        Self::new(point.0)
    }
}

impl Display for TrackNo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "track: {n}", n = self.0)
    }
}

/// A value which is not a valid track number (1..=99).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvalidTrackNo(i128);

impl InvalidTrackNo {
    /// Creates from the attempted value.
    pub fn new<N>(attempt: N) -> Self
    where
        i128: From<N>,
    {
        Self(attempt.into())
    }
}

impl Display for InvalidTrackNo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid track number: {:#06X}", self.0)
    }
}

impl Error for InvalidTrackNo {
    // Does not `provide` io::ErrorKind: context dependent InvalidData / InvalidInput
}

impl RedbookError for InvalidTrackNo {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toc::tocentry::{PointKind, b0000, b0010};

    use rstest::rstest;

    #[test]
    fn usable_in_const_context() {
        // compile-time proof: these only compile if TrackNo & Point are usable in const contexts
        const ONE: TrackNo = TrackNo::strict_new(1);
        const MAX: TrackNo = TrackNo::MAX;
        const NEW_OK: Option<TrackNo> = TrackNo::checked_new(42_u8);
        const NEW_ZERO: Option<TrackNo> = TrackNo::checked_new(0_u8);
        const NEW_OVER: Option<TrackNo> = TrackNo::checked_new(100_u8);
        const CAST: usize = ONE.cast();
        const AS_U8: u8 = ONE.cast();
        const EQ: bool = ONE == TrackNo::strict_new(1);
        const NE: bool = ONE != TrackNo::strict_new(2);
        const LT: bool = ONE < MAX;
        const LEADIN_KIND: PointKind = Point(0xAA).kind();
        const LEADIN_IS_LEADIN: bool = b0000::LEADOUT_TRACK_ID.is_leadout();

        // cross-check the const-evaluated values against runtime evaluation
        let one = TrackNo::strict_new(1);
        assert_eq!(NEW_OK, TrackNo::checked_new(42_u8));
        assert_eq!(NEW_ZERO, None);
        assert_eq!(NEW_OVER, None);
        assert_eq!(CAST, one.cast::<usize>());
        assert_eq!(AS_U8, one.cast::<u8>());
        assert_eq!(EQ, one == TrackNo::strict_new(1));
        assert_eq!(NE, one != TrackNo::strict_new(2));
        assert_eq!(LT, one < TrackNo::MAX);
        assert_eq!(LEADIN_KIND, Point(0xAA).kind());
        assert_eq!(LEADIN_IS_LEADIN, b0000::LEADOUT_TRACK_ID.is_leadout());
    }

    #[rstest]
    #[case(Point(0x00), false, false, PointKind::Unknown(0))]
    #[case(Point(0x01), true, false, PointKind::Normal(TrackNo::strict_new(1)))]
    #[case(Point(42), true, false, PointKind::Normal(TrackNo::strict_new(42)))]
    #[case(Point(99), true, false, PointKind::Normal(TrackNo::strict_new(99)))]
    #[case(Point(100), false, false, PointKind::Unknown(100))]
    #[case(b0000::LEADOUT_TRACK_ID, false, true, PointKind::LeadOut)]
    #[case(b0010::LEADOUT_TRACK_ID, false, true, PointKind::LeadOut)]
    #[case(b0010::FIRST_TRACK_ID, false, false, PointKind::FirstTrackInfo)]
    #[case(b0010::LAST_TRACK_ID, false, false, PointKind::LastTrackInfo)]
    #[case(Point(0xB0), false, false, PointKind::Unknown(0xB0))]
    fn point_classification(
        #[case] point: Point,
        #[case] is_normal: bool,
        #[case] is_leadin: bool,
        #[case] kind: PointKind,
    ) {
        assert_eq!(point.is_normal(), is_normal);
        assert_eq!(point.is_leadout(), is_leadin);
        assert_eq!(point.kind(), kind);
    }

    #[test]
    fn leadout_after_track() {
        let leadout = b0010::LEADOUT_TRACK_ID;
        let track = Point(1);
        assert!(leadout > track);

        let mut toc = [leadout, track];
        toc.sort();
        assert_eq!(toc[0], track);
        assert_eq!(toc[1], leadout);
    }
}

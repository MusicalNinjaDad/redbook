//! Provides [`TocEntries`] the primary view of a Table of Contents with all data which can be
//! provided by SCSI MMC calls

use std::{num::NonZeroUsize, ops::Deref, slice};

use cdtoc::Toc;
use itertools::Itertools;
use try_partialord::TrySort;

use crate::{
    disc::Track,
    toc::{Point, PointKind},
};

use super::{
    Frame, TocError, TrackNo,
    control::{self, Ctrl},
    error::InvalidOrder,
    tocentry::{self, TocEntry},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// A collection of [`TocEntry`]s, neatly grouped and sorted.
///
/// # Construction
///
/// Construction is available via `FromIterator<TocEntry> for Result<TocEntries, TocError>`
///
/// # Conversion & compatibility
///
/// Conversion is provided *to* [`cdtoc::Toc`] from both `TocEntries` (consuming) and `&TocEntries`
/// (required data is copy). This is a lossy process.
///
/// No conversion is provided *from* [`cdtoc::Toc`] as data would be missing for [`Control`],
/// session info and the [`InfoEntry`]s
pub struct TocEntries {
    entries: Vec<TocEntry>,
    format: Format,
}

/// Filtering helpers over iterators of [`TocEntry`] references.
///
/// Automatically implemented for every `Iterator<Item = &TocEntry>`.
pub trait TocEntryFilter<'e>: Iterator<Item = &'e TocEntry> + Sized {
    /// Keep only entries with an audio control code (not a data track), via [`Ctrl::is_audio`].
    fn filter_audio(self) -> impl Iterator<Item = &'e TocEntry> {
        self.filter(|entry| entry.is_audio())
    }

    /// Keep only entries with a data control code, via [`Ctrl::is_data`].
    fn filter_data(self) -> impl Iterator<Item = &'e TocEntry> {
        self.filter(|entry| entry.is_data())
    }

    /// Keep only entries which represent normal tracks (Point 1..99)
    fn filter_tracks(self) -> impl Iterator<Item = &'e TocEntry> {
        self.filter(|&entry| entry.point().is_normal())
    }

    /// Keep only entries which represent leadouts (Point 0xA2 / 0xAA)
    fn filter_leadouts(self) -> impl Iterator<Item = &'e TocEntry> {
        self.filter(|&entry| entry.point().is_leadout())
    }

    /// Map consecutive track / lead-out entries to [`Track`]s with audio tracks only, where the
    /// duration of each track is calculated from the start position of the next entry.
    ///
    /// # Notes
    /// - When the next entry is a data track, the fixed offset between audio & data sessions is
    ///   subtracted from the duration.
    fn filter_map_tracks(self) -> impl Iterator<Item = Track<'static>> {
        self.filter(|entry| entry.point().is_normal() || entry.point().is_leadout())
            // .filter_map_windows() does not exist.
            // `map().flatten()` is equivalent - see example in docs for `flatten()`
            .map_windows(|[this_track, next_track]| {
                this_track.is_audio_track().then_some(())?;

                let mut duration = next_track.start()?.saturating_sub(this_track.start()?);

                if next_track.is_data() {
                    duration = duration.saturating_sub(TocEntries::OFFSET_BEFORE_DATA)
                }

                Some(Track::new(
                    this_track.trackno()?,
                    this_track.start()?,
                    duration,
                ))
            })
            .flatten()
    }
}

impl<'e, I> TocEntryFilter<'e> for I where I: Iterator<Item = &'e TocEntry> + Sized {}

impl TocEntries {
    /// There is a fixed offset between audio & data sessions
    const OFFSET_BEFORE_DATA: Frame = Frame::strict_new(11400);

    /// Provides an iterator over *borrowed* [&TocEntry][TocEntry]s.
    ///
    /// # Note
    ///
    /// [TocEntries] does not directly implement [IntoIterator], but `&TocEntries` does.
    /// Either use `TocEntries.iter()` or `&TocEntries` in a for loop or anywhere else which
    /// expects an `IntoIterator`.
    pub fn iter(&self) -> slice::Iter<'_, TocEntry> {
        self.into_iter()
    }

    /// Provides an iterator over the audio tracks as [`Track`]s with duration calculated based
    /// upon the start position of the next track / leadout.
    ///
    /// # TODO
    /// - TODO: #110 handle discs with data before audio, or multiple audio sessions
    pub fn audio_tracks(&self) -> impl Iterator<Item = Track<'static>> {
        self.iter().filter_map_tracks()
    }

    /// Get a given *audio* track. Returns `None` if the track is not an audio track on this disc.
    pub fn track(&self, track: TrackNo) -> Option<Track<'static>> {
        self.iter()
            .skip_while(|entry| entry.trackno() != Some(track))
            .filter_map_tracks()
            .next()
    }
}

/// Whether only the final leadout is present, or leadouts are available for every session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// Summary form TOC
    ///
    /// # Note
    /// - If multiple sessions exist, only the final leadout is available.
    /// - No dedicated information entries are available
    B0000,
    /// Full form TOC.
    ///
    /// # Note
    /// - Every session has a leadout available
    /// - Dedicated information entries are present for each session
    /// - Includes the number of sessions found
    B0010(NonZeroUsize),
}

impl<'entries> IntoIterator for &'entries TocEntries {
    type Item = &'entries TocEntry;

    type IntoIter = std::slice::Iter<'entries, TocEntry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl TryFrom<TocEntries> for Toc {
    type Error = TocError;

    fn try_from(entries: TocEntries) -> Result<Self, Self::Error> {
        Self::try_from(&entries)
    }
}

impl TryFrom<&TocEntries> for Toc {
    type Error = TocError;

    fn try_from(entries: &TocEntries) -> Result<Self, Self::Error> {
        let audio = entries
            .iter()
            .filter_audio()
            .filter_tracks()
            .filter_map(TocEntry::start)
            .map(Frame::cast)
            .collect();

        let data = entries
            .iter()
            .filter_data()
            .filter_tracks()
            .filter_map(TocEntry::start)
            .map(Frame::cast)
            .next();

        let leadout = entries
            .iter()
            .rev()
            .filter_leadouts()
            .filter_map(TocEntry::start)
            .map(Frame::cast)
            .next()
            .ok_or(TocError::NotFound)?;

        Ok(Toc::from_parts(audio, data, leadout)?)
    }
}

impl FromIterator<TocEntry> for Result<TocEntries, TocError> {
    fn from_iter<I: IntoIterator<Item = TocEntry>>(iter: I) -> Self {
        let _span = tracing::debug_span!("FromIterator<TocEntry> for Result<TocEntries, TocError>");
        // use tocentry::FirstLast::*;

        let mut entries: Vec<_> = iter
            .into_iter()
            .filter(|entry| entry.point() != Point::ZERO)
            .collect();

        (!entries.is_empty()).ok_or(TocError::NotFound)?;

        // INVARIANT: all tracks are expected to be sorted
        entries.try_sort().map_err(|_| TocError::MultipleDiscs)?;

        dbg!(&entries);

        // We can rely on PartialOrd for TocEntry to ensure that all entries are the same format
        let format = entries
            .first()
            .map(TocEntry::format)
            .ok_or(TocError::NotFound)?;

        dbg!(&format);

        dbg!(entries.first());

        match format {
            Format::B0000 => {
                let leadout_count = entries.iter().filter_leadouts().count();
                (leadout_count == 1).ok_or(TocError::LeadoutMismatch {
                    sessions: None,
                    leadouts: leadout_count,
                })?;

                let last_track_kind = entries
                    .iter()
                    .rev()
                    .filter_tracks()
                    .next()
                    .map(Ctrl::track_kind);
                let leadout_kind = entries
                    .iter()
                    .filter_leadouts()
                    .next()
                    .map(Ctrl::track_kind);
                (last_track_kind == leadout_kind).ok_or(TocError::NotFound)?;
            }
            Format::B0010(_) => {
                for session in entries.chunk_by(|this, next| this.session() == next.session()) {
                    let mut session_entries = session.iter();
                    let first_track_info = session_entries
                        .next()
                        .filter(|&entry| matches!(entry.point().kind(), PointKind::FirstTrackInfo))
                        .ok_or(TocError::NotFound)?;
                    dbg!(&first_track_info);
                    let last_track_info = session_entries
                        .next()
                        .filter(|&entry| matches!(entry.point().kind(), PointKind::LastTrackInfo))
                        .ok_or(TocError::NotFound)?;
                    dbg!(&last_track_info);
                    let first_track = session_entries
                        .next()
                        .filter(|&entry| matches!(entry.point().kind(), PointKind::Normal(_)))
                        .ok_or(TocError::NotFound)?;
                    dbg!(&first_track);
                    let mut reversed = session_entries.rev();
                    let leadout = reversed
                        .find(|&entry| matches!(entry.point().kind(), PointKind::LeadOut))
                        .ok_or(TocError::NotFound)?;
                    dbg!(&leadout);
                    let last_track = reversed
                        .next()
                        .filter(|&entry| matches!(entry.point().kind(), PointKind::Normal(_)))
                        .ok_or(TocError::NotFound)?;
                    dbg!(&last_track);

                    dbg!(first_track_info.trackno());
                    dbg!(first_track.trackno());

                    (first_track_info.trackno() == first_track.trackno()).ok_or(
                        TocError::InfoMismatch {
                            entry: *first_track_info,
                            found: *first_track,
                        },
                    )?;

                    (last_track_info.trackno() == last_track.trackno()).ok_or(
                        TocError::InfoMismatch {
                            entry: *last_track_info,
                            found: *last_track,
                        },
                    )?;
                }
            }
        }

        Ok(TocEntries { entries, format })
    }
}

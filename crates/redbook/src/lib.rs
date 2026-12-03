// Unsafe restricted to dedicated wrapper modules.
// Modules are individually annotated `forbid` or `expect`.
// Many additional safety lints are defined in `Cargo.toml`
#![deny(unsafe_code)]
//
// This lint is only applicable to library, not associated binaries.
#![deny(missing_docs)]
//
// All experimental features are only enabled when on a toolchain where they are still unstable and
// behave as expected.
#![cfg_attr(unstable_const_bool, feature(const_bool))]
#![cfg_attr(unstable_const_cmp, feature(const_cmp))]
#![cfg_attr(unstable_const_convert, feature(const_convert))]
#![cfg_attr(unstable_const_destruct, feature(const_destruct))]
#![cfg_attr(unstable_const_ops, feature(const_ops))]
#![cfg_attr(unstable_const_option_ops, feature(const_option_ops))]
#![cfg_attr(unstable_const_result_trait_fn, feature(const_result_trait_fn))]
#![cfg_attr(unstable_const_trait_impl, feature(const_trait_impl))]
#![cfg_attr(unstable_const_try, feature(const_try))]
#![cfg_attr(unstable_default_field_values, feature(default_field_values))]
#![cfg_attr(
    unstable_error_generic_member_access,
    feature(error_generic_member_access)
)]
#![cfg_attr(unstable_error_iter, feature(error_iter))]
#![cfg_attr(unstable_error_reporter, feature(error_reporter))]
#![cfg_attr(unstable_exact_div, feature(exact_div))]
#![cfg_attr(unstable_exact_size_is_empty, feature(exact_size_is_empty))]
#![cfg_attr(unstable_integer_casts, feature(integer_casts))]
#![cfg_attr(unstable_integer_cast_extras, feature(integer_cast_extras))]
#![cfg_attr(unstable_iter_array_chunks, feature(iter_array_chunks))]
#![cfg_attr(unstable_iter_map_windows, feature(iter_map_windows))]
#![cfg_attr(unstable_iterator_try_collect, feature(iterator_try_collect))]
#![cfg_attr(unstable_negative_impls, feature(negative_impls))]
#![cfg_attr(unstable_os_str_split_at, feature(os_str_split_at))]
#![cfg_attr(unstable_path_absolute_method, feature(path_absolute_method))]
#![cfg_attr(unstable_ptr_metadata, feature(ptr_metadata))]
#![cfg_attr(unstable_raw_os_error_ty, feature(raw_os_error_ty))]
#![cfg_attr(unstable_structural_match, feature(structural_match))]
#![cfg_attr(unstable_trait_alias, feature(trait_alias))]
#![cfg_attr(unstable_try_blocks_heterogeneous, feature(try_blocks_heterogeneous))]
#![cfg_attr(all(test, unstable_fn_traits), feature(fn_traits))]
#![cfg_attr(all(test, unstable_offset_of_slice), feature(offset_of_slice))]
#![feature(derive_const)]

//! A load of glue for working with CDDA CD digital audio as per RedBook (IEC 60908:1999)
//!
//! This library provides "glue", bringing together direct hardware access and crates which cover
//! different parts of the CD audio landscape into a single, coherent whole.
//!
//! # End-to-end functionality
//!
//! 1. **Hardware access** Read audio data from a CD
//! 2. **Parse & lookup** information on the album, generate tags  & embeddable coverart
//! 3. **Encode music** to wav or flac
//!
//! # Why?
//!
//! I wanted to create my own cd ripper and found two problems:
//!
//! 1. The only crate available to read data from a CD has lots of undocumented unsafe code and
//!    doesn't make use of any specialised OS or driver functionality, just going straight to
//!    hardware. Auditing was as much work as re-implementing, and re-implementing allowed me to
//!    leverage OS-specific IO-Controls and thereby also make use of any OS and driver
//!    functionality.
//! 2. There are a load of great crates out there for each of the other bits of the process, but
//!    glueing them together into a coherent whole needed a lot of code. Those great crates are used
//!    here and worth naming:
//!      - [cdtoc](https://crates.io/crates/cdtoc) - for handling all the online & generic
//!        representations of a TOC
//!      - [musicbrainz_rs](https://crates.io/crates/musicbrainz_rs) - for querying MusicBrainz and
//!        parsing the results
//!      - [metaflac](https://crates.io/crates/metaflac) - for tagging FLAC files
//!      - [flacenc](https://crates.io/crates/flacenc) - for encoding to FLAC (currently slightly
//!        broken after changes to `portable_simd` earlier this year)
//!
//! # Examples & navigating the crate
//!
//! ## Hardware access
//!
//! - [`CdDrive`] gives a platform-specific representation (currently windows only, with linux soon
//!   & mac later).
//! - [`CdDrives`] can safely enumerate all available drives on the system.
//!
//! ### List all available drives
//!
//! ```
//! # fn main() -> redbook::Result<()> {
//! use redbook::{CdDrives, Drive, RedbookError};
//! let cx = Default::default();
//! for drive in CdDrives::all(cx)? {
//!     match drive {
//!         Ok(drive) => {
//!             println!("found a drive with a disc loaded at: {p}", p = drive.path().display());
//!             println!("{n} audio tracks on the CD", n = drive.toc().audio_tracks().count());
//!         }
//!         Err(error) => eprintln!("unable to open drive. {e}", e = error.full_message()),
//!     }
//! }
//! redbook::Result::Ok(())
//! # }
//! ```
//!
//! ## Logical CDs
//!
//! - [`Disc`] represents a logical CD. This is the main starting point for all data and actions you
//!   take on the CD itself and integrates:
//!     - [`musicbrainz_rs`] for online data retrieval and extensive metadata information,
//!     - [`cdtoc`] for a simple, portable representation of a specific disc
//!     - [`metaflac`] for tags & images
//!
//! ### Lookup a disc on musicbrainz and generate tags
//!
//! ```no_run
//! use redbook::{Disc, disc::DiscError, TrackNo};
//!
//! use cdtoc::Toc;
//! use metaflac::block::{Picture, VorbisComment};
//!
//! # fn main() -> Result<(), DiscError> {
//! let toc = Toc::from_cdtoc("B+B7+5F69+B9CB+10AE5+159AD+1C81D+21B3D+266C7+2BB8B+2E82C+35B3B+393A3")?;
//! let mut definitely_maybe = Disc::try_from(toc)?;
//!
//! definitely_maybe.update_musicbrainz()?;
//! definitely_maybe.update_cover_art()?;
//!
//! let shakermaker: VorbisComment = definitely_maybe.tag_for(TrackNo::strict_new(2)).expect("data available after calling update_musicbrainz");
//! let cover: Option<&Picture> = definitely_maybe.cover_art();
//!
//! Result::Ok(())
//! # }
//! ```
//!
//! ## Parsing CD contents
//!
//! - [`TocEntries`] provides a fully typed and parsed view of the Table of Contents read from a CD.
//! - [`CdaFile`][crate::toc::cda::CdaFile] handles windows .cda files
//! - [`TrackNo`], [`Frame`], [`ByteSize`][crate::toc::ByteSize], [`Msf`][crate::toc::ByteSize]
//!   provide type-safe, semantically valid units for working with audio CDs
//! - modules [`tocentry`][crate::toc::tocentry] & [`control`][toc::control] provide the ability to
//!   represent and parse the individual toc entries from both `b0000` & `b0010` formats.
//!
//! ## A CD ripper in 20 lines
//!
//! Three top-level types wrap everything you need:
//!
//! - [`AudioCd`] - A CD in a drive combining the physical and logical abstractions in one place
//!   with functionality to read the disc contents, lookup details online, then rip a track
//! - [`RippedTrack`] - The raw pcm data and accompanying meta data (name, artwork etc.)
//! - [`RipProgress`] - To keep your user happy with a progress bar in the UI
//!
//! A simple ripper can be constructed in a few steps. A more full-featured example is included in
//! this crate as the binary `rip-cli` and an even more full-fetured one showing thread-cancellation
//! is available in the separate crate `redbook-rip` in the same repo.
//!
//! ```no_run
//! use std::{fs::{self, File}, io::Write};
//! use redbook::{AudioCd, CdDrives, RipProgress, TrackNo, Result, drive::DriveError};
//! use thread_safely::Controller;
//! # fn main() -> Result<()> {
//! // Allow for status updates & cancellation mid-rip
//! let (rip_controller, rip_context) = Controller::<RipProgress>::new();
//!
//! // Find & open the first available CD drive
//! let mut available_drives = CdDrives::all(rip_context)?;
//! let mut first_drive = available_drives
//!     .next()
//!     .ok_or(DriveError::NoDrivesFound)??;
//! let mut cd = AudioCd::try_from(first_drive)?;
//!
//! // Get additional meta data from musicbrainz
//! cd.disc_mut().update_musicbrainz()?;
//!
//! // Rip a track
//! let track_1 = cd.rip(TrackNo::strict_new(1))?;
//!
//! // Encode to flac
//! let flac = track_1.to_flac()?;
//!
//! // Decide where to store the music
//! let album_directory = track_1.directory();
//! fs::create_dir_all(&album_directory)?;
//!
//! // Save the flac file
//! let flac_path = album_directory.join(track_1.filename()).with_extension("flac");
//! let mut flac_file = File::create_new(&flac_path)?;
//! flac_file.write_all(flac.as_slice())?;
//!
//! // Add tags to the file
//! track_1.add_tags_to(&flac_path)?;
//!
//! // Save the coverart as cover.jpg
//! if let (Some(filename), Some(artwork)) = (track_1.coverart_filename(), track_1.coverart.as_ref()) {
//!     fs::write(album_directory.join(filename?), &artwork.data)?;
//! }
//! # Result::Ok(())
//! # }
//! ```
//!
//! # Structure
//!
//! ## Main entry point
//!
//! The main entry point is [AudioCd] which provides a single struct representing a CD loaded into a
//! physical drive and allows for:
//!
//! - reading data from the disc
//! - looking up metadata online
//! - creating vorbis tags
//! - encoding music to flac & wav
//!
//! Additionally there are the following lower-level entry points to the crate
//!
//! ## Hardware access
//!
//! In reducing order of abstraction (from highest-level to lowest-level)
//!
//! - [`CdDrives`]  - platform specific iterator over all available physical drives
//! - [`CdDrive`]   - platform specific representation of a physical drive
//! - [`Drive`]     - general trait providing high-level capabilities for a physical drive
//! - [`drive::CdDrives<DEV>`] & [`drive::CdDrive<DEV>`] - general versions of [`CdDrives`] &
//!   [`CdDrive`]
//! - [`Device`]    - general trait describing the low-level capabilities of a device able to read
//!   CDs
//!
//! ## CD contents
//!
//! In reducing order of abstraction (from highest-level to lowest-level)
//!
//! - [`Disc`]          - a physical CD with its table of contents, tracks, and metadata
//! - [`RippedTrack`]   - the music, coverart and relevant tags for a track
//! - [`Track`]         - a track on a physical CD. This struct cannot stand alone, as it requires
//!   information on relevant [`Disc`] in order to be meaningful.
//! - [`TrackNo`]       - a track number: always within the redbook range 1..=99
//! - [`Point`][toc::Point] - a raw POINT field value from a TOC entry, incl. "special" codes
//!   (lead-out, first/last track info)
//! - [`TocEntries`]    - a CD's Table of Contents
//! - [`TocEntry`][toc::TocEntry] - a single entry from a Table of Contents
//! - [`TrackEntry`][toc::TrackEntry], [`LeadoutEntry`][toc::LeadoutEntry] &
//!   [`InfoEntry`][toc::InfoEntry] - the classified payloads of a [`TocEntry`][toc::TocEntry]
//! - [`Control`][toc::Control] - technical control code associated with a TOC entry
//! - [`Frame`]         - The primary measure of time. CD data is split into `Frames` each of which
//!   represent 1/75s audio
//! - [`Msf`][`frame::Msf`] - Minutes, seconds, frames: time as stored in sub-code channels on a
//!   physical disc. Prefer [`Frame`]s wherever possible as Msf cannot guarantee e.g sec < 60.
//! - [`ByteSize`][frame::ByteSize] - a size in bytes, e.g. [`Frame::SIZE_IN_BYTES`] or
//!   [`Frame::size`]
//!
//! ## Platform specifics
//!
//! Various safe wrappers around platform specific aspects of audio CD access. See the individual
//! platform module docs for information
//!
//! **Currently windows-only**
//!
//! - [win] - windows-specifics
//!
//! # Technical
//!
//! The module [`drive`] contains the everything you need to implement your own access layer.
//! [`sys`] contains specific low-level implementations for supported OSes (currently windows with
//! linux soon & mac later)
//!
//! ## Tracing
//!
//! Redbook leverages [tracing](https://crates.io/crates/tracing). Info, Warn & Error messages are
//! designed to be directly usable as output from a CLI binary. Debug & Trace information is
//! designed to assist with log file analysis.
//!
//! ## Testing
//!
//! The [`test_fixtures`] module provides access to the suite of album data which is used for
//! testing `redbook`.
//!
//! All low-level device access is fully mocked and uses the test data to provide meaningful return
//! values.
//!
//! ## Cross-platform development
//!
//! The top-level struct [`AudioCd`] plus type aliases [`CdDrives`] & [`CdDrive`] are cfg-gated to
//! provide easy access to the the relevant platform-specific implementations.
//!
//! Direct access to all platform-specific variants is available by naming the module path.
//!
//! Your code will always compile: it will use the provided mocks (see: [Testing](#testing)) for
//! foreign platforms and for `#[cfg(test)]` & `#[cfg(doc)]`. That means you don't need to battle
//! with your IDE or rust-analyzer to get full support, but you should take care to add
//! platform-specific cfg-gates if you directly name and use platform-specific code.
//!
//! ## Errors
//!
//! The library uses a structured error hierarchy (see [`error`] for the full conventions; a diagram
//! of the full tree is in the `Errors` section of `README.md`):
//!
//! 1. [`Error`] - the crate-root enum, used by APIs which span multiple domains (e.g.
//!    [`AudioCd::open`], [`AudioCd::rip`]); [`Result`] defaults to it.
//! 2. Domain errors - `toc::TocError`, `disc::DiscError`, `drive::DriveError` &
//!    `drive::error::DeviceError`, `track::EncodingError`, returned by most public signatures as
//!    `Result<_, DomainError>`. (`disc::error` additionally holds the nested `TaggingError`,
//!    `IoError`, `TocMismatch` & `UnknownMimeType`; `win::WinError` is the OS-coloured `io::Error`
//!    wrapper consumed at the `Device` boundary, and `win::CdaError` covers `.cda` parsing.)
//! 3. Leaf errors - variants of the domain enums, or dedicated leaf structs (e.g.
//!    `toc::error::InvalidTrackNo`) which carry the offending value. Variants wrapping a foreign
//!    error hold it in a single tuple field (e.g. `CdToc(cdtoc::TocError)`,
//!    `MetaflacError(metaflac::Error)`).
//!
//! All error types are hand-rolled: they implement [`std::error::Error`] and are `Send + Sync +
//! 'static`. Error enums are deliberately not `#[non_exhaustive]` (extending them is a
//! semver-breaking change, preferred over forced `_ =>` arms downstream). Context is the data which
//! led to the error, stored in the variant itself - there is no stringly-typed `.context(...)` API;
//! constructors which capture a wrapped value allow closure-free `.map_err(MyError::new)`, and
//! `From` conversions make `?` work directly.
//!
//! `source()` returns the directly wrapped error, so a wrapped OS error keeps its raw OS error code
//! all the way down; a wrapped error is not also rendered by `Display`, while data-carrying
//! variants are rendered by `Display` and return `None` from `source()`.
//!
//! Every error type implements [`RedbookError`][error::RedbookError], which provides
//! [`into_io_error`][error::RedbookError::into_io_error] for interop with IO-centric downstream
//! code — but deliberately *not* `From<This> for io::Error`, so that each call site makes an
//! explicit decision about the [`io::ErrorKind`], whether to wrap the error as a source, and how to
//! handle an underlying `io::Error` further down the stack. Relevant cases also implement
//! `From<This> for other_crate::Error` for the glued crates (`cdtoc`, `musicbrainz_rs`, `flacenc`,
//! `metaflac`), which mainly unwrap a wrapped foreign error.
//!
//! # Safety
//!
//! The major driver for directly including hardware access in redbook was the lack of auditable
//! safety considerations in unsafe code in the only alternative available. As such, safety is taken
//! *very seriously* and you can rely on the following to assist with any audits:
//!
//! - Unsafe code is limited to specific hardware access modules.
//! - Every module not requiring unsafe is annotated `#[forbid(unsafe_code)]` as high-up the module
//!   tree as possible.
//! - Every unsafe block is annotated `#[expect(unsafe_code, reason "...")]`
//! - A wide selection of unsafe-specific lints are set to `forbid` in `Cargo.toml`. Lints which
//!   fail for generated bindings are set to `deny`.
//! - All unsafe code includes full safety comments.
//! - All ffi calls are also mocked with full safety instructions, ensuring that IDE integration
//!   provides these details in-situ. The correctness of the mock signatures is validated on every
//!   test run.
//! - We use miri to check for potential UB (thanks to the mocks we can create tests for miri to run
//!   that validate all the unsafe callsites)
//! - It goes without saying but, ALL unsafe code is *hand crafted by humans*. Agents.md
//!   specifically forbids any unsafe code changes or generation.
//!
//! # Multi-threading
//!
//! Realistically any application reading data from a CD will want to run IO in a background thread
//! leaving the main thread available for UI updates etc.
//!
//! [`AudioCd`], [CdDrive] & [CdDrives] require a [`Context::<RipProgress>`][thread_safely::Context]
//! from the [`thread_safely`] crate which provides a means for providing status updates /
//! cancelling long-running IO (e.g. reading an entire track).
//!
//! Great care has been taken to ensure [`Send`] & [`Sync`] are sound, as such multi-threaded
//! applications will need to wrap an [`AudioCd`] in an `Arc<Mutex<AudioCd>>`. This isn't a smell,
//! it's a proper use of those wrappers. A [`Disc`] cannot be [`Sync`] as this would allow one
//! thread to update the meta-data while another was in the process of reading the same meta-data
//! for a given [`Track`].
//!
//! Likewise, [`Clone`] is implemented in a sound manner for low-level [`Device`]s by generating an
//! additional handle to the underlying device rather than simply re-using the existing one.
//!
//! # Nightly only
//!
//! This crate is nightly only for a few reasons:
//! - I want to rely on downstream crates which use nightly features, in particular: leveraging
//!   `portable_simd` in [`flacenc`]; `try_trait_v2` for [`exit_safely`] in binaries & tracing
//!   ergonomics via [`tracing_result`].
//! - I find many of the ergonomic benefits worth the toolchain restriction.
//! - I want to support development of the language and stabilisation of new features.
//!
//! The crate uses [`build_safely`] to ensure that every experimental feature behaves as expected
//! and to avoid future lint errors for stable features

pub use audiocd::{AudioCd, RipProgress};
pub use disc::Disc;
pub use drive::{Device, Drive};
pub use error::{Error, RedbookError, Result};
pub use ripped_track::RippedTrack;
pub use toc::{Frame, TocEntries, TrackNo};

#[forbid(unsafe_code)]
mod audiocd;

#[forbid(unsafe_code)]
pub mod disc;

#[forbid(unsafe_code)]
pub mod drive;

#[forbid(unsafe_code)]
pub mod error;

#[expect(
    unsafe_code,
    reason = "provides unsafe methods to convert to raw pointer"
)]
pub mod raw_data;

#[forbid(unsafe_code)]
mod ripped_track;

pub mod sys;

#[forbid(unsafe_code)]
pub(crate) mod tags;

#[forbid(unsafe_code)]
#[doc(hidden)]
pub mod test_fixtures;

#[forbid(unsafe_code)]
pub mod toc;

/// Platform specific default CdDrive type
///
/// To define an individually parameterised alternative use `drive::CdDrive<DEV>`
pub type CdDrive = drive::CdDrive<sys::win::DriveHandle>;

/// Platform specific iterator over the default CdDrive type
///
/// To define an individually parameterised alternative use `drive::CdDrives<DEV>`
pub type CdDrives = drive::CdDrives<sys::win::DriveHandle>;

use rustix::event::{poll, PollFd, PollFlags, Timespec};
use std::{
	borrow::Cow,
	io::Read,
	os::fd::AsFd,
	path::{Path, PathBuf},
	time::{Duration, Instant},
};

use wl_clipboard_rs::{
	copy::{self, Error as CopyError, MimeSource, MimeType, Options, ServeRequests, Source},
	paste::{self, get_contents, Error as PasteError, Seat},
	utils::is_primary_selection_supported,
};

#[cfg(feature = "image-data")]
use super::encode_as_png;
use super::{
	into_unknown, paths_from_uri_list, paths_to_uri_list, LinuxClipboardKind, WaitConfig,
	KDE_EXCLUSION_HINT, KDE_EXCLUSION_MIME,
};
use crate::common::Error;
#[cfg(feature = "image-data")]
use crate::common::ImageData;

#[cfg(feature = "image-data")]
const MIME_PNG: &str = "image/png";

const MIME_URI: &str = "text/uri-list";

pub(crate) struct Clipboard {}

impl TryInto<copy::ClipboardType> for LinuxClipboardKind {
	type Error = Error;

	fn try_into(self) -> Result<copy::ClipboardType, Self::Error> {
		match self {
			LinuxClipboardKind::Clipboard => Ok(copy::ClipboardType::Regular),
			LinuxClipboardKind::Primary => Ok(copy::ClipboardType::Primary),
			LinuxClipboardKind::Secondary => Err(Error::ClipboardNotSupported),
		}
	}
}

impl TryInto<paste::ClipboardType> for LinuxClipboardKind {
	type Error = Error;

	fn try_into(self) -> Result<paste::ClipboardType, Self::Error> {
		match self {
			LinuxClipboardKind::Clipboard => Ok(paste::ClipboardType::Regular),
			LinuxClipboardKind::Primary => Ok(paste::ClipboardType::Primary),
			LinuxClipboardKind::Secondary => Err(Error::ClipboardNotSupported),
		}
	}
}

fn add_clipboard_exclusions(exclude_from_history: bool, sources: &mut Vec<MimeSource>) {
	if exclude_from_history {
		sources.push(MimeSource {
			source: Source::Bytes(Box::from(KDE_EXCLUSION_HINT)),
			mime_type: MimeType::Specific(String::from(KDE_EXCLUSION_MIME)),
		});
	}
}

fn options(wait: WaitConfig, selection: LinuxClipboardKind) -> Result<Options, Error> {
	let mut opts = Options::new();
	opts.foreground(matches!(wait, WaitConfig::Forever));
	if matches!(wait, WaitConfig::Once) {
		opts.serve_requests(ServeRequests::Only(1));
	}
	opts.clipboard(selection.try_into()?);
	Ok(opts)
}

fn handle_copy_error(e: copy::Error) -> Error {
	match e {
		CopyError::PrimarySelectionUnsupported => Error::ClipboardNotSupported,
		other => into_unknown(other),
	}
}

fn handle_paste_error(e: paste::Error) -> Error {
	match e {
		PasteError::PrimarySelectionUnsupported => Error::ClipboardNotSupported,
		other => into_unknown(other),
	}
}

fn handle_clipboard_read<T, F: FnOnce(Vec<u8>) -> Result<T, Error>>(
	selection: LinuxClipboardKind,
	mime: paste::MimeType,
	into_requested_data: F,
) -> Result<T, Error> {
	handle_clipboard_read_limited(selection, mime, super::MAX_BYTES, into_requested_data)
}

fn read_bytes(
	mut pipe: impl Read + AsFd,
	limit: usize,
	timeout: Duration,
) -> Result<Vec<u8>, Error> {
	let deadline = Instant::now() + timeout;
	let mut bytes = Vec::new();
	let mut chunk = [0u8; 8192];
	loop {
		let left = deadline.saturating_duration_since(Instant::now());
		if left.is_zero() {
			return Err(Error::unknown("clipboard read timed out"));
		}
		let timeout = Timespec { tv_sec: left.as_secs() as _, tv_nsec: left.subsec_nanos() as _ };
		match poll(&mut [PollFd::new(&pipe, PollFlags::IN)], Some(&timeout)) {
			Ok(0) => return Err(Error::unknown("clipboard read timed out")),
			Ok(_) => {}
			Err(rustix::io::Errno::INTR) => continue,
			Err(error) => return Err(into_unknown(error)),
		}
		let count = chunk.len().min(limit.saturating_sub(bytes.len()).saturating_add(1));
		match pipe.read(&mut chunk[..count]) {
			Ok(0) => return Ok(bytes),
			Ok(count) if bytes.len().saturating_add(count) <= limit => {
				bytes.extend_from_slice(&chunk[..count])
			}
			Ok(_) => return Err(Error::unknown("clipboard data exceeds the size limit")),
			Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
			Err(error) => return Err(into_unknown(error)),
		}
	}
}

fn handle_clipboard_read_limited<T, F: FnOnce(Vec<u8>) -> Result<T, Error>>(
	selection: LinuxClipboardKind,
	mime: paste::MimeType,
	limit: usize,
	into_requested_data: F,
) -> Result<T, Error> {
	let result = get_contents(selection.try_into()?, Seat::Unspecified, mime);
	match result {
		Ok((pipe, _)) => into_requested_data(read_bytes(pipe, limit, Duration::from_secs(4))?),
		Err(PasteError::ClipboardEmpty) | Err(PasteError::NoMimeType) => {
			Err(Error::ContentNotAvailable)
		}
		Err(err) => Err(handle_paste_error(err)),
	}
}

impl Clipboard {
	pub(crate) fn get_formats(&self) -> Result<Vec<String>, Error> {
		match paste::get_mime_types(paste::ClipboardType::Regular, Seat::Unspecified) {
			Ok(formats) if formats.len() <= 256 => Ok(formats.into_iter().collect()),
			Ok(_) => Err(Error::ConversionFailure),
			Err(PasteError::ClipboardEmpty) | Err(PasteError::NoMimeType) => Ok(Vec::new()),
			Err(error) => Err(handle_paste_error(error)),
		}
	}

	pub(crate) fn get_bytes(&self, format: &str, limit: usize) -> Result<Vec<u8>, Error> {
		handle_clipboard_read_limited(
			LinuxClipboardKind::Clipboard,
			paste::MimeType::Specific(format),
			limit,
			Ok,
		)
	}

	pub(crate) fn set_bytes(&self, formats: &[(&str, &[u8])]) -> Result<(), Error> {
		let sources = formats
			.iter()
			.map(|(mime, bytes)| MimeSource {
				source: Source::Bytes(bytes.to_vec().into_boxed_slice()),
				mime_type: MimeType::Specific((*mime).to_owned()),
			})
			.collect();
		options(WaitConfig::None, LinuxClipboardKind::Clipboard)?
			.copy_multi(sources)
			.map_err(handle_copy_error)
	}

	pub(crate) fn new() -> Result<Self, Error> {
		// Check if it's possible to communicate with the wayland compositor
		match is_primary_selection_supported() {
			// We don't care if the primary clipboard is supported or not, `wl-clipboard-rs` will fail
			// if not and we don't want to duplicate more of their logic.
			Ok(_) => Ok(Self {}),
			Err(e) => Err(into_unknown(e)),
		}
	}

	pub(crate) fn clear(&mut self, selection: LinuxClipboardKind) -> Result<(), Error> {
		let selection = selection.try_into()?;
		copy::clear(selection, copy::Seat::All).map_err(handle_copy_error)
	}

	pub(crate) fn get_text(&mut self, selection: LinuxClipboardKind) -> Result<String, Error> {
		handle_clipboard_read(selection, paste::MimeType::Text, |contents| {
			String::from_utf8(contents).map_err(|_| Error::ConversionFailure)
		})
	}

	pub(crate) fn set_text(
		&self,
		text: Cow<'_, str>,
		selection: LinuxClipboardKind,
		wait: WaitConfig,
		exclude_from_history: bool,
	) -> Result<(), Error> {
		let opts = options(wait, selection)?;
		let mut sources = Vec::with_capacity(if exclude_from_history { 2 } else { 1 });

		sources.push(MimeSource {
			source: Source::Bytes(text.into_owned().into_bytes().into_boxed_slice()),
			mime_type: MimeType::Text,
		});

		add_clipboard_exclusions(exclude_from_history, &mut sources);

		opts.copy_multi(sources).map_err(handle_copy_error)
	}

	pub(crate) fn get_html(&mut self, selection: LinuxClipboardKind) -> Result<String, Error> {
		handle_clipboard_read(selection, paste::MimeType::Specific("text/html"), |contents| {
			String::from_utf8(contents).map_err(|_| Error::ConversionFailure)
		})
	}

	pub(crate) fn set_html(
		&self,
		html: Cow<'_, str>,
		alt: Option<Cow<'_, str>>,
		selection: LinuxClipboardKind,
		wait: WaitConfig,
		exclude_from_history: bool,
	) -> Result<(), Error> {
		let opts = options(wait, selection)?;
		let mut sources = {
			let cap = [true, alt.is_some(), exclude_from_history]
				.map(|v| usize::from(v as u8))
				.iter()
				.sum();
			Vec::with_capacity(cap)
		};

		if let Some(alt) = alt {
			sources.push(MimeSource {
				source: Source::Bytes(alt.into_owned().into_bytes().into_boxed_slice()),
				mime_type: MimeType::Text,
			});
		}

		sources.push(MimeSource {
			source: Source::Bytes(html.into_owned().into_bytes().into_boxed_slice()),
			mime_type: MimeType::Specific(String::from("text/html")),
		});

		add_clipboard_exclusions(exclude_from_history, &mut sources);

		opts.copy_multi(sources).map_err(handle_copy_error)
	}

	#[cfg(feature = "image-data")]
	pub(crate) fn get_image(
		&mut self,
		selection: LinuxClipboardKind,
	) -> Result<ImageData<'static>, Error> {
		use std::io::Cursor;

		handle_clipboard_read(selection, paste::MimeType::Specific(MIME_PNG), |buffer| {
			let image = image::io::Reader::new(Cursor::new(buffer))
				.with_guessed_format()
				.map_err(|_| Error::ConversionFailure)?
				.decode()
				.map_err(|_| Error::ConversionFailure)?;
			let image = image.into_rgba8();

			Ok(ImageData {
				width: image.width() as usize,
				height: image.height() as usize,
				bytes: image.into_raw().into(),
			})
		})
	}

	#[cfg(feature = "image-data")]
	pub(crate) fn set_image(
		&mut self,
		image: ImageData,
		selection: LinuxClipboardKind,
		wait: WaitConfig,
		exclude_from_history: bool,
	) -> Result<(), Error> {
		let opts = options(wait, selection)?;
		let image = encode_as_png(&image)?;

		let mut sources = Vec::with_capacity(if exclude_from_history { 2 } else { 1 });

		sources.push(MimeSource {
			source: Source::Bytes(image.into()),
			mime_type: MimeType::Specific(String::from(MIME_PNG)),
		});

		add_clipboard_exclusions(exclude_from_history, &mut sources);

		opts.copy_multi(sources).map_err(handle_copy_error)
	}

	pub(crate) fn get_file_list(
		&mut self,
		selection: LinuxClipboardKind,
	) -> Result<Vec<PathBuf>, Error> {
		handle_clipboard_read(selection, paste::MimeType::Specific(MIME_URI), |contents| {
			Ok(paths_from_uri_list(contents))
		})
	}

	pub(crate) fn set_file_list(
		&self,
		file_list: &[impl AsRef<Path>],
		selection: LinuxClipboardKind,
		wait: WaitConfig,
		exclude_from_history: bool,
	) -> Result<(), Error> {
		let opts = options(wait, selection)?;
		let files = paths_to_uri_list(file_list)?;
		let mut sources = Vec::with_capacity(if exclude_from_history { 2 } else { 1 });
		sources.push(MimeSource {
			source: Source::Bytes(files.into_bytes().into_boxed_slice()),
			mime_type: MimeType::Specific(String::from(MIME_URI)),
		});

		add_clipboard_exclusions(exclude_from_history, &mut sources);

		opts.copy_multi(sources).map_err(handle_copy_error)
	}
}

#[cfg(test)]
mod bounded_reads {
	use super::*;
	use std::io::Write;
	use std::os::unix::net::UnixStream;

	#[test]
	fn accepts_exact_size_and_rejects_one_byte_more() {
		for (contents, accepted) in [(b"abcd".as_slice(), true), (b"abcde".as_slice(), false)] {
			let (read, mut write) = UnixStream::pair().unwrap();
			write.write_all(contents).unwrap();
			drop(write);
			let result = read_bytes(read, 4, Duration::from_secs(1));
			if accepted {
				assert_eq!(result.unwrap(), contents);
			} else {
				assert!(result.is_err());
			}
		}
	}

	#[test]
	fn stalled_source_has_a_deadline() {
		let (read, _write) = UnixStream::pair().unwrap();
		let start = Instant::now();
		assert!(read_bytes(read, 4, Duration::from_millis(25)).is_err());
		assert!(start.elapsed() < Duration::from_secs(1));
	}
}

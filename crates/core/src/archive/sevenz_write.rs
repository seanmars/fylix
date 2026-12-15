//! Writing 7z archives for [`super::compress`]: LZMA2 in solid blocks. A block holds a bounded
//! number of files, all open while it is compressed, so an unreadable file is skipped before it
//! goes in (as for zip) and no more than that many handles are open at once.

use std::cell::Cell;
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use sevenz_rust2::encoder_options::Lzma2Options;
use sevenz_rust2::{ArchiveEntry, ArchiveWriter, NtTime, SourceReader};

use super::{
    ArchiveError, CompressFormat, CompressOptions, CompressSummary, Entry, ExtractProgress,
};

/// Files in one solid block, each open until the block is written.
const FILES_PER_BLOCK: usize = 1024;

/// LZMA2 preset (0-9): 6 is xz's default, close to 7-Zip's "Normal".
const LEVEL: u32 = 6;

/// Encoder threads at most: each takes about 100 MB at [`LEVEL`].
const MAX_THREADS: usize = 4;

/// Uncompressed bytes each encoder thread takes at a time.
const CHUNK: u64 = 32 << 20;

/// Shared by the sources of a block, which the writer reads one after another on this thread.
struct Tally<'a> {
    done: Cell<u64>,
    files: Cell<u64>,
    total: u64,
    opts: &'a CompressOptions<'a>,
    /// The source whose read failed, reported in place of the writer's own error.
    failed: Cell<Option<(PathBuf, io::Error)>>,
}

/// One file of a block: reports progress, and stops the writer when cancelled.
struct Source<'a> {
    file: File,
    path: &'a Path,
    tally: &'a Tally<'a>,
    ended: bool,
}

impl Read for Source<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.ended {
            return Ok(0);
        }
        if self.tally.opts.cancel.load(Ordering::Relaxed) {
            return Err(io::Error::other("cancelled"));
        }
        let n = match self.file.read(buf) {
            Ok(n) => n,
            Err(source) => {
                self.tally
                    .failed
                    .set(Some((self.path.to_path_buf(), source)));
                return Err(io::Error::other("source unreadable"));
            }
        };
        let tally = self.tally;
        if n == 0 {
            self.ended = true;
            tally.files.set(tally.files.get() + 1);
        } else {
            tally.done.set(tally.done.get() + n as u64);
            (tally.opts.progress)(ExtractProgress {
                done: tally.done.get(),
                total: tally.total,
                files: tally.files.get(),
            });
        }
        Ok(n)
    }
}

fn lzma2() -> Lzma2Options {
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(MAX_THREADS);
    Lzma2Options::from_level_mt(LEVEL, u32::try_from(threads).unwrap_or(1), CHUNK)
}

fn stamped(mut entry: ArchiveEntry, modified: Option<std::time::SystemTime>) -> ArchiveEntry {
    if let Some(time) = modified.and_then(|m| NtTime::try_from(m).ok()) {
        entry.last_modified_date = time;
        entry.has_last_modified_date = true;
    }
    entry
}

type Block<'a> = Vec<(ArchiveEntry, SourceReader<Source<'a>>)>;

/// Compresses `block` as one solid block and empties it. A cancel sets `summary.cancelled`.
fn push_block<W: Write + io::Seek>(
    writer: &mut ArchiveWriter<W>,
    block: &mut Block<'_>,
    tally: &Tally<'_>,
    summary: &mut CompressSummary,
) -> Result<(), ArchiveError> {
    if block.is_empty() {
        return Ok(());
    }
    let (entries, sources) = std::mem::take(block).into_iter().unzip();
    match writer.push_archive_entries(entries, sources) {
        Ok(_) => Ok(()),
        Err(_) if tally.opts.cancel.load(Ordering::Relaxed) => {
            summary.cancelled = true;
            Ok(())
        }
        Err(source) => Err(match tally.failed.take() {
            Some((path, source)) => ArchiveError::ReadSource {
                path,
                format: CompressFormat::SevenZip,
                source,
            },
            None => ArchiveError::WriteSevenZip { source },
        }),
    }
}

pub(super) fn write(
    file: File,
    entries: &[Entry],
    total: u64,
    summary: &mut CompressSummary,
    opts: &CompressOptions<'_>,
) -> Result<(), ArchiveError> {
    let seven_err = |source| ArchiveError::WriteSevenZip { source };
    let mut writer = ArchiveWriter::new(BufWriter::new(file)).map_err(seven_err)?;
    writer.set_content_methods(vec![lzma2().into()]);
    let tally = Tally {
        done: Cell::new(0),
        files: Cell::new(0),
        total,
        opts,
        failed: Cell::new(None),
    };
    let mut block: Block<'_> = Vec::new();
    for entry in entries {
        if opts.cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            return Ok(());
        }
        match entry {
            Entry::Dir { name, modified } => {
                let dir = ArchiveEntry::new_directory(name.trim_end_matches('/'));
                writer
                    .push_archive_entry::<File>(stamped(dir, *modified), None)
                    .map_err(seven_err)?;
                summary.dirs += 1;
            }
            Entry::File {
                path,
                name,
                size,
                modified,
            } => {
                let Ok(file) = File::open(path) else {
                    summary.skipped += 1;
                    continue;
                };
                let item = stamped(ArchiveEntry::new_file(name), *modified);
                if *size == 0 {
                    writer
                        .push_archive_entry::<File>(item, None)
                        .map_err(seven_err)?;
                    summary.files += 1;
                    continue;
                }
                let source = Source {
                    file,
                    path,
                    tally: &tally,
                    ended: false,
                };
                block.push((item, SourceReader::new(source)));
                if block.len() == FILES_PER_BLOCK {
                    push_block(&mut writer, &mut block, &tally, summary)?;
                    if summary.cancelled {
                        return Ok(());
                    }
                }
            }
        }
    }
    push_block(&mut writer, &mut block, &tally, summary)?;
    if summary.cancelled {
        return Ok(());
    }
    summary.files += tally.files.get();
    let write_err = |source| ArchiveError::WriteSevenZip {
        source: sevenz_rust2::Error::from(source),
    };
    let mut out = writer.finish().map_err(write_err)?;
    out.flush().map_err(write_err)?;
    Ok(())
}

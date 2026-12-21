//! How much of a file is also held by something else: a snapshot, or a
//! reflinked copy. `FS_IOC_FIEMAP` marks such extents, for any user who can
//! open the file. Removing the file does not free them.

use std::io;
use std::path::Path;

use rustix::fs::{CWD, Mode, OFlags, openat};
use rustix::ioctl::{Opcode, Updater, ioctl, opcode};

/// Smaller files are not asked: they hold little, and there are many.
pub(super) const ASK_FROM: u64 = 1024 * 1024;
/// At most this many files are asked per tree, so a huge one stays quick.
pub(super) const ASK_LIMIT: usize = 5_000;
/// At most this many calls per file (each reads up to [`EXTENTS`] extents).
const CALL_LIMIT: usize = 256;

/// `FIEMAP_EXTENT_LAST` and `FIEMAP_EXTENT_SHARED`.
const LAST: u32 = 0x1;
const SHARED: u32 = 0x2000;
const EXTENTS: usize = 64;

/// `struct fiemap_extent`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Extent {
    logical: u64,
    physical: u64,
    length: u64,
    reserved64: [u64; 2],
    flags: u32,
    reserved: [u32; 3],
}

/// `struct fiemap`, without its trailing array.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Header {
    start: u64,
    length: u64,
    flags: u32,
    mapped_extents: u32,
    extent_count: u32,
    reserved: u32,
}

/// `struct fiemap` with room for [`EXTENTS`] extents.
#[repr(C)]
struct Request {
    header: Header,
    extents: [Extent; EXTENTS],
}

const _: () = assert!(size_of::<Header>() == 32);
const _: () = assert!(size_of::<Extent>() == 56);
const _: () = assert!(size_of::<Request>() == 32 + 56 * EXTENTS);

/// `FS_IOC_FIEMAP`: `_IOWR('f', 11, struct fiemap)`, sized by the header alone.
const FIEMAP: Opcode = opcode::read_write::<Header>(b'f', 11);

/// The bytes of the regular file at the real path `path` in extents that
/// something else holds too. Fails when the file cannot be opened or its
/// filesystem does not say.
pub(super) fn shared_bytes(path: &Path) -> io::Result<u64> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = openat(CWD, path, flags, Mode::empty())?;
    let mut request = Box::new(Request {
        header: Header::default(),
        extents: [Extent::default(); EXTENTS],
    });
    let mut total = 0u64;
    let mut start = 0u64;
    for _ in 0..CALL_LIMIT {
        request.header = Header {
            start,
            length: u64::MAX - start,
            extent_count: EXTENTS as u32,
            ..Header::default()
        };
        // SAFETY: `FIEMAP` is the kernel's opcode for `struct fiemap`,
        // whose layout `Request` repeats (sizes checked above). The kernel
        // writes at most `extent_count` extents after the header, and
        // `Request` has room for exactly that many.
        unsafe { ioctl(&file, Updater::<FIEMAP, Request>::new(&mut request)) }?;
        let found = (request.header.mapped_extents as usize).min(EXTENTS);
        let Some(last) = request.extents[..found].last() else {
            break;
        };
        for e in &request.extents[..found] {
            if e.flags & SHARED != 0 {
                total = total.saturating_add(e.length);
            }
        }
        let next = last.logical.saturating_add(last.length);
        if last.flags & LAST != 0 || next <= start {
            break;
        }
        start = next;
    }
    Ok(total)
}

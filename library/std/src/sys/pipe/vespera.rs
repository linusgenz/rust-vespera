// pipe/vespera.rs

use crate::io;
use crate::sys::fd::FileDesc;
use crate::sys::pal::{c, cvt};

pub type Pipe = FileDesc;

/// Creates a unidirectional POSIX pipe via `libvesp::pipe()`.
///
/// Returns `(read_end, write_end)` backed by POSIX `int` file descriptors.
#[inline]
pub fn pipe() -> io::Result<(Pipe, Pipe)> {
    let mut fds: [c::RawFd; 2] = [-1, -1];
    cvt(unsafe { c::pipe(fds.as_mut_ptr()) })?;

    unsafe {
        let read_end = FileDesc::from_raw_fd(fds[0]);
        let write_end = FileDesc::from_raw_fd(fds[1]);
        Ok((read_end, write_end))
    }
}

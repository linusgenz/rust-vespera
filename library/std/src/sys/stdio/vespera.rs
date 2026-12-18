// sys/stdio/vespera.rs

use crate::io;
use crate::sys::pal::{c, cvt_r};

pub struct Stdin;
pub struct Stdout;
pub struct Stderr;

impl Stdin {
    pub const fn new() -> Stdin {
        Stdin
    }
}

impl io::Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let ret = cvt_r(|| unsafe {
            c::read(c::STDIN_FILENO, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len())
        })?;
        Ok(ret as usize)
    }
}

impl Stdout {
    pub const fn new() -> Stdout {
        Stdout
    }
}

impl io::Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let ret = cvt_r(|| unsafe {
            c::write(c::STDOUT_FILENO, buf.as_ptr() as *const core::ffi::c_void, buf.len())
        })?;
        Ok(ret as usize)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Stderr {
    pub const fn new() -> Stderr {
        Stderr
    }
}

impl io::Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let ret = cvt_r(|| unsafe {
            c::write(c::STDERR_FILENO, buf.as_ptr() as *const core::ffi::c_void, buf.len())
        })?;
        Ok(ret as usize)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub const STDIN_BUF_SIZE: usize = 8 * 1024;

pub fn is_ebadf(err: &io::Error) -> bool {
    err.raw_os_error() == Some(c::EBADF)
}

pub fn panic_output() -> Option<impl io::Write> {
    Some(Stderr::new())
}

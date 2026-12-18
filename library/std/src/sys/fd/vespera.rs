// fd/vespera.rs
//
// FileDesc backed by VesperaOS's POSIX int file descriptor table (libvesp).

use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut, Read};
use crate::sys::pal::{c, cvt_r};
use crate::sys::unsupported;

#[derive(Debug)]
#[unstable(feature = "vespera_platform", issue = "none")]
pub struct FileDesc(c::RawFd);

impl FileDesc {
    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn try_clone(&self) -> io::Result<Self> {
        self.duplicate()
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        let ret = cvt_r(|| unsafe {
            c::read(self.0, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len())
        })?;
        Ok(ret as usize)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_vectored(&self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        io::default_read_vectored(|b| self.read(b), bufs)
    }

    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn is_read_vectored(&self) -> bool {
        false
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_to_end(&self, buf: &mut Vec<u8>) -> io::Result<usize> {
        let mut me = self;
        (&mut me).read_to_end(buf)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
        let offset: c::off_t = offset.try_into().map_err(|_| {
            io::const_error!(io::ErrorKind::InvalidInput, "offset exceeds off_t::MAX")
        })?;
        let ret = cvt_r(|| unsafe {
            c::pread(self.0, buf.as_mut_ptr() as *mut core::ffi::c_void, buf.len(), offset)
        })?;
        Ok(ret as usize)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_buf(&self, mut cursor: BorrowedCursor<'_, u8>) -> io::Result<()> {
        let ret = cvt_r(|| unsafe {
            c::read(
                self.0,
                cursor.as_mut().as_mut_ptr().cast::<core::ffi::c_void>(),
                cursor.capacity(),
            )
        })?;
        // SAFETY: `ret` bytes were written into the uninitialized prefix of the buffer.
        unsafe {
            cursor.advance(ret as usize);
        }
        Ok(())
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_buf_at(&self, mut cursor: BorrowedCursor<'_, u8>, offset: u64) -> io::Result<()> {
        let offset: c::off_t = offset.try_into().map_err(|_| {
            io::const_error!(io::ErrorKind::InvalidInput, "offset exceeds off_t::MAX")
        })?;
        let ret = cvt_r(|| unsafe {
            c::pread(
                self.0,
                cursor.as_mut().as_mut_ptr().cast::<core::ffi::c_void>(),
                cursor.capacity(),
                offset,
            )
        })?;
        unsafe {
            cursor.advance(ret as usize);
        }
        Ok(())
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn read_vectored_at(&self, bufs: &mut [IoSliceMut<'_>], offset: u64) -> io::Result<usize> {
        io::default_read_vectored(|b| self.read_at(b, offset), bufs)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        let ret = cvt_r(|| unsafe {
            c::write(self.0, buf.as_ptr() as *const core::ffi::c_void, buf.len())
        })?;
        Ok(ret as usize)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn write_vectored(&self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        io::default_write_vectored(|b| self.write(b), bufs)
    }

    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn is_write_vectored(&self) -> bool {
        false
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
        let offset: c::off_t = offset.try_into().map_err(|_| {
            io::const_error!(io::ErrorKind::InvalidInput, "offset exceeds off_t::MAX")
        })?;
        let ret = cvt_r(|| unsafe {
            c::pwrite(self.0, buf.as_ptr() as *const core::ffi::c_void, buf.len(), offset)
        })?;
        Ok(ret as usize)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn write_vectored_at(&self, bufs: &[IoSlice<'_>], offset: u64) -> io::Result<usize> {
        io::default_write_vectored(|b| self.write_at(b, offset), bufs)
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn flush(&self) -> io::Result<()> {
        Ok(())
    }

    // VesperaOS does not implicitly inherit open fds across spawn_realm();
    // only explicitly passed handles in spawn_config are inherited.
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn set_cloexec(&self) -> io::Result<()> {
        Ok(())
    }

    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn set_nonblocking(&self, _nonblocking: bool) -> io::Result<()> {
        unsupported()
    }

    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn duplicate(&self) -> io::Result<FileDesc> {
        let fd = cvt_r(|| unsafe { c::dup(self.0) })?;
        Ok(FileDesc(fd))
    }

    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn as_raw_fd(&self) -> c::RawFd {
        self.0
    }

    /// # Safety
    /// `fd` must be a valid, exclusively owned POSIX file descriptor.
    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub unsafe fn from_raw_fd(fd: c::RawFd) -> FileDesc {
        FileDesc(fd)
    }

    #[inline]
    #[unstable(feature = "vespera_platform", issue = "none")]
    pub fn into_raw_fd(self) -> c::RawFd {
        let fd = self.0;
        core::mem::forget(self);
        fd
    }
}

#[unstable(feature = "vespera_platform", issue = "none")]
impl Drop for FileDesc {
    fn drop(&mut self) {
        unsafe {
            let _ = c::close(self.0);
        }
    }
}

#[unstable(feature = "vespera_platform", issue = "none")]
impl<'a> Read for &'a FileDesc {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (**self).read(buf)
    }

    fn read_buf(&mut self, cursor: BorrowedCursor<'_, u8>) -> io::Result<()> {
        (**self).read_buf(cursor)
    }

    fn read_vectored(&mut self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        (**self).read_vectored(bufs)
    }

    #[inline]
    fn is_read_vectored(&self) -> bool {
        (**self).is_read_vectored()
    }
}

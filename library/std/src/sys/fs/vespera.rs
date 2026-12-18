// sys/fs/vespera.rs

use crate::ffi::{CStr, OsStr, OsString};
use crate::fmt;
use crate::fs::TryLockError;
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut, SeekFrom};
use crate::mem::MaybeUninit;
use crate::os::vespera::ffi::OsStrExt;
use crate::path::{Path, PathBuf};
use crate::sys::fd::FileDesc;
pub use crate::sys::fs::common::Dir;
use crate::sys::pal::{c, cvt, cvt_r};
use crate::sys::pal::util::cstr;
use crate::sys::time::SystemTime;
use crate::sys::unsupported;

#[derive(Clone)]
pub struct FileAttr {
    stat: c::stat,
}

impl FileAttr {
    pub fn size(&self) -> u64 {
        self.stat.st_size.max(0) as u64
    }

    pub fn perm(&self) -> FilePermissions {
        FilePermissions { mode: self.stat.st_mode & 0o7777 }
    }

    pub fn file_type(&self) -> FileType {
        let mode = self.stat.st_mode & c::S_IFMT;
        if mode != 0 {
            FileType { mode }
        } else {
            FileType::from_vstat_type(self.stat.v_node_type)
        }
    }

    pub fn modified(&self) -> io::Result<SystemTime> {
        if self.stat.st_mtim.tv_sec != 0 || self.stat.st_mtim.tv_nsec != 0 {
            SystemTime::new(self.stat.st_mtim.tv_sec, self.stat.st_mtim.tv_nsec)
        } else {
            SystemTime::new(self.stat.st_mtime as i64, 0)
        }
    }

    pub fn accessed(&self) -> io::Result<SystemTime> {
        if self.stat.st_atim.tv_sec != 0 || self.stat.st_atim.tv_nsec != 0 {
            SystemTime::new(self.stat.st_atim.tv_sec, self.stat.st_atim.tv_nsec)
        } else {
            SystemTime::new(self.stat.st_atime as i64, 0)
        }
    }

    pub fn created(&self) -> io::Result<SystemTime> {
        SystemTime::new(self.stat.v_crtime as i64, 0)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilePermissions {
    mode: c::mode_t,
}

const WRITE_BITS: c::mode_t = 0o222;

impl FilePermissions {
    pub fn readonly(&self) -> bool {
        self.mode & WRITE_BITS == 0
    }

    pub fn set_readonly(&mut self, readonly: bool) {
        if readonly {
            self.mode &= !WRITE_BITS;
        } else {
            self.mode |= 0o200;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct FileType {
    mode: c::mode_t,
}

impl FileType {
    fn from_vstat_type(vtype: u8) -> Self {
        let mode = match vtype {
            c::VSTAT_TYPE_FILE => c::S_IFREG,
            c::VSTAT_TYPE_DIR => c::S_IFDIR,
            c::VSTAT_TYPE_SYMLINK => c::S_IFLNK,
            c::VSTAT_TYPE_CHARDEV => c::S_IFCHR,
            c::VSTAT_TYPE_BLOCKDEV => c::S_IFBLK,
            _ => 0,
        };
        FileType { mode }
    }

    fn from_dirent_type(dtype: c::dirent_type_t) -> Option<Self> {
        let mode = match dtype {
            c::DT_DIR => c::S_IFDIR,
            c::DT_REG | c::DT_EXEC => c::S_IFREG,
            c::DT_LNK => c::S_IFLNK,
            c::DT_CHR => c::S_IFCHR,
            c::DT_BLK => c::S_IFBLK,
            c::DT_FIFO => c::S_IFIFO,
            c::DT_SOCK => c::S_IFSOCK,
            _ => return None,
        };
        Some(FileType { mode })
    }

    pub fn is_dir(&self) -> bool {
        self.mode == c::S_IFDIR
    }

    pub fn is_file(&self) -> bool {
        self.mode == c::S_IFREG
    }

    pub fn is_symlink(&self) -> bool {
        self.mode == c::S_IFLNK
    }
}

#[derive(Copy, Clone, Debug, Default)]
pub struct FileTimes {}

impl FileTimes {
    pub fn set_accessed(&mut self, _t: SystemTime) {}
    pub fn set_modified(&mut self, _t: SystemTime) {}
}

#[derive(Clone, Debug)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
}

impl OpenOptions {
    pub fn new() -> OpenOptions {
        OpenOptions {
            read: false,
            write: false,
            append: false,
            truncate: false,
            create: false,
            create_new: false,
        }
    }

    pub fn read(&mut self, read: bool) {
        self.read = read;
    }
    pub fn write(&mut self, write: bool) {
        self.write = write;
    }
    pub fn append(&mut self, append: bool) {
        self.append = append;
    }
    pub fn truncate(&mut self, truncate: bool) {
        self.truncate = truncate;
    }
    pub fn create(&mut self, create: bool) {
        self.create = create;
    }
    pub fn create_new(&mut self, create_new: bool) {
        self.create_new = create_new;
    }

    fn flags(&self) -> io::Result<core::ffi::c_int> {
        let mut flags: core::ffi::c_int = match (self.read, self.write, self.append) {
            (true, false, false) => c::O_RDONLY,
            (false, true, false) => c::O_WRONLY,
            (true, true, false) => c::O_RDWR,
            (_, _, true) => {
                if self.read {
                    c::O_RDWR | c::O_APPEND
                } else {
                    c::O_WRONLY | c::O_APPEND
                }
            }
            (false, false, false) => {
                return Err(io::const_error!(
                    io::ErrorKind::InvalidInput,
                    "OpenOptions: at least one of read/write/append must be set"
                ));
            }
        };

        if self.create_new {
            flags |= c::O_CREAT | c::O_EXCL;
        } else if self.create {
            flags |= c::O_CREAT;
        }
        if self.truncate {
            flags |= c::O_TRUNC;
        }

        Ok(flags)
    }
}

pub struct File {
    fd: FileDesc,
}

impl File {
    pub fn open(path: &Path, opts: &OpenOptions) -> io::Result<File> {
        let p = cstr(path)?;
        let flags = opts.flags()?;
        let fd = cvt_r(|| unsafe { c::open(p.as_ptr(), flags, 0o666 as core::ffi::c_int) })?;
        Ok(File { fd: unsafe { FileDesc::from_raw_fd(fd) } })
    }

    pub fn file_attr(&self) -> io::Result<FileAttr> {
        let mut stat_buf = MaybeUninit::<c::stat>::uninit();
        cvt(unsafe { c::fstat(self.fd.as_raw_fd(), stat_buf.as_mut_ptr()) })?;
        Ok(FileAttr { stat: unsafe { stat_buf.assume_init() } })
    }

    pub fn fsync(&self) -> io::Result<()> {
        cvt_r(|| unsafe { c::fsync(self.fd.as_raw_fd()) })?;
        Ok(())
    }

    pub fn datasync(&self) -> io::Result<()> {
        cvt_r(|| unsafe { c::fdatasync(self.fd.as_raw_fd()) })?;
        Ok(())
    }

    pub fn lock(&self) -> io::Result<()> {
        unsupported()
    }

    pub fn lock_shared(&self) -> io::Result<()> {
        unsupported()
    }

    pub fn try_lock(&self) -> Result<(), TryLockError> {
        Err(TryLockError::Error(io::const_error!(
            io::ErrorKind::Unsupported,
            "file locking not supported on VesperaOS"
        )))
    }

    pub fn try_lock_shared(&self) -> Result<(), TryLockError> {
        Err(TryLockError::Error(io::const_error!(
            io::ErrorKind::Unsupported,
            "file locking not supported on VesperaOS"
        )))
    }

    pub fn unlock(&self) -> io::Result<()> {
        unsupported()
    }

    pub fn truncate(&self, size: u64) -> io::Result<()> {
        let size: c::off_t = size.try_into().map_err(|_| {
            io::const_error!(io::ErrorKind::InvalidInput, "size exceeds off_t::MAX")
        })?;
        cvt_r(|| unsafe { c::ftruncate(self.fd.as_raw_fd(), size) })?;
        Ok(())
    }

    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.fd.read(buf)
    }

    pub fn read_vectored(&self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        self.fd.read_vectored(bufs)
    }

    pub fn is_read_vectored(&self) -> bool {
        self.fd.is_read_vectored()
    }

    pub fn read_buf(&self, cursor: BorrowedCursor<'_, u8>) -> io::Result<()> {
        self.fd.read_buf(cursor)
    }

    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        self.fd.write(buf)
    }

    pub fn write_vectored(&self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        self.fd.write_vectored(bufs)
    }

    pub fn is_write_vectored(&self) -> bool {
        self.fd.is_write_vectored()
    }

    pub fn flush(&self) -> io::Result<()> {
        self.fd.flush()
    }

    pub fn seek(&self, pos: SeekFrom) -> io::Result<u64> {
        let (offset, whence) = match pos {
            SeekFrom::Start(off) => (off as c::off_t, c::SEEK_SET),
            SeekFrom::End(off) => (off as c::off_t, c::SEEK_END),
            SeekFrom::Current(off) => (off as c::off_t, c::SEEK_CUR),
        };

        let ret = cvt(unsafe { c::lseek(self.fd.as_raw_fd(), offset, whence) })?;
        Ok(ret as u64)
    }

    pub fn size(&self) -> Option<io::Result<u64>> {
        match self.file_attr() {
            Ok(attr) if attr.file_type().is_file() => Some(Ok(attr.size())),
            _ => None,
        }
    }

    pub fn tell(&self) -> io::Result<u64> {
        self.seek(SeekFrom::Current(0))
    }

    pub fn duplicate(&self) -> io::Result<File> {
        Ok(File { fd: self.fd.duplicate()? })
    }

    pub fn set_permissions(&self, perm: FilePermissions) -> io::Result<()> {
        cvt_r(|| unsafe { c::fchmod(self.fd.as_raw_fd(), perm.mode) })?;
        Ok(())
    }

    pub fn set_times(&self, _times: FileTimes) -> io::Result<()> {
        unsupported()
    }

    pub fn as_raw_fd(&self) -> c::RawFd {
        self.fd.as_raw_fd()
    }

    pub fn into_raw_fd(self) -> c::RawFd {
        self.fd.into_raw_fd()
    }
}

impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("File").field("fd", &self.fd.as_raw_fd()).finish()
    }
}

#[derive(Debug)]
pub struct DirBuilder {}

impl DirBuilder {
    pub fn new() -> DirBuilder {
        DirBuilder {}
    }

    pub fn mkdir(&self, p: &Path) -> io::Result<()> {
        let path = cstr(p)?;
        cvt(unsafe { c::mkdir(path.as_ptr(), 0o777) })?;
        Ok(())
    }
}

pub struct ReadDir {
    dirp: *mut c::DIR,
    dir_path: PathBuf,
}

unsafe impl Send for ReadDir {}
unsafe impl Sync for ReadDir {}

impl fmt::Debug for ReadDir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadDir").field("dir_path", &self.dir_path).finish()
    }
}

impl Drop for ReadDir {
    fn drop(&mut self) {
        unsafe {
            let _ = c::closedir(self.dirp);
        }
    }
}

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;

    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        loop {
            unsafe { *c::__errno_location() = 0 };
            let entry_ptr = unsafe { c::readdir(self.dirp) };
            if entry_ptr.is_null() {
                let err = unsafe { *c::__errno_location() };
                return if err == 0 {
                    None
                } else {
                    Some(Err(io::Error::from_raw_os_error(err)))
                };
            }

            let entry = unsafe { &*entry_ptr };
            let name_bytes = unsafe { CStr::from_ptr(entry.d_name.as_ptr()) }.to_bytes();
            if name_bytes == b"." || name_bytes == b".." {
                continue;
            }

            let file_name = OsStr::from_bytes(name_bytes).to_os_string();
            return Some(Ok(DirEntry {
                dir_path: self.dir_path.clone(),
                file_name,
                d_type: entry.d_type,
            }));
        }
    }
}

pub struct DirEntry {
    dir_path: PathBuf,
    file_name: OsString,
    d_type: c::dirent_type_t,
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.dir_path.join(&self.file_name)
    }

    pub fn file_name(&self) -> OsString {
        self.file_name.clone()
    }

    pub fn metadata(&self) -> io::Result<FileAttr> {
        stat(&self.path())
    }

    pub fn file_type(&self) -> io::Result<FileType> {
        if let Some(ft) = FileType::from_dirent_type(self.d_type) {
            Ok(ft)
        } else {
            self.metadata().map(|m| m.file_type())
        }
    }
}

pub fn readdir(p: &Path) -> io::Result<ReadDir> {
    let path = cstr(p)?;
    let dirp = unsafe { c::opendir(path.as_ptr()) };
    if dirp.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(ReadDir { dirp, dir_path: p.to_path_buf() })
}

pub fn unlink(p: &Path) -> io::Result<()> {
    let path = cstr(p)?;
    cvt(unsafe { c::unlink(path.as_ptr()) })?;
    Ok(())
}

pub fn rename(old: &Path, new: &Path) -> io::Result<()> {
    let old_c = cstr(old)?;
    let new_c = cstr(new)?;
    cvt(unsafe { c::rename(old_c.as_ptr(), new_c.as_ptr()) })?;
    Ok(())
}

pub fn set_perm(p: &Path, perm: FilePermissions) -> io::Result<()> {
    let path = cstr(p)?;
    cvt_r(|| unsafe { c::chmod(path.as_ptr(), perm.mode) })?;
    Ok(())
}

pub fn set_times(_p: &Path, _times: FileTimes) -> io::Result<()> {
    unsupported()
}

pub fn set_times_nofollow(_p: &Path, _times: FileTimes) -> io::Result<()> {
    unsupported()
}

pub fn rmdir(p: &Path) -> io::Result<()> {
    let path = cstr(p)?;
    cvt(unsafe { c::rmdir(path.as_ptr()) })?;
    Ok(())
}

pub fn remove_dir_all(path: &Path) -> io::Result<()> {
    let attr = stat(path)?;
    if !attr.file_type().is_dir() {
        return unlink(path);
    }
    for entry in readdir(path)? {
        let entry = entry?;
        let entry_path = entry.path();
        if entry.file_type()?.is_dir() {
            remove_dir_all(&entry_path)?;
        } else {
            unlink(&entry_path)?;
        }
    }
    rmdir(path)
}

pub fn exists(path: &Path) -> io::Result<bool> {
    match stat(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn readlink(_p: &Path) -> io::Result<PathBuf> {
    unsupported()
}

pub fn symlink(_original: &Path, _link: &Path) -> io::Result<()> {
    unsupported()
}

pub fn link(_src: &Path, _dst: &Path) -> io::Result<()> {
    unsupported()
}

pub fn stat(p: &Path) -> io::Result<FileAttr> {
    let path = cstr(p)?;
    let mut stat_buf = MaybeUninit::<c::stat>::uninit();
    cvt(unsafe { c::stat(path.as_ptr(), stat_buf.as_mut_ptr()) })?;
    Ok(FileAttr { stat: unsafe { stat_buf.assume_init() } })
}

pub fn lstat(p: &Path) -> io::Result<FileAttr> {
    stat(p)
}

pub fn canonicalize(p: &Path) -> io::Result<PathBuf> {
    let path = cstr(p)?;
    let mut buf = vec![0u8; 4096];
    let res = unsafe { c::realpath(path.as_ptr(), buf.as_mut_ptr() as *mut core::ffi::c_char) };
    if res.is_null() {
        return Err(io::Error::last_os_error());
    }
    let bytes = unsafe { CStr::from_ptr(res) }.to_bytes();
    Ok(PathBuf::from(OsStr::from_bytes(bytes).to_os_string()))
}

pub fn copy(from: &Path, to: &Path) -> io::Result<u64> {
    let reader = File::open(from, &{
        let mut o = OpenOptions::new();
        o.read(true);
        o
    })?;
    let writer = File::open(to, &{
        let mut o = OpenOptions::new();
        o.write(true);
        o.create(true);
        o.truncate(true);
        o
    })?;

    let mut buf = [0u8; 8192];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let mut written = 0;
        while written < n {
            let w = writer.write(&buf[written..n])?;
            if w == 0 {
                return Err(io::const_error!(io::ErrorKind::WriteZero, "failed to write whole buffer"));
            }
            written += w;
        }
        total += n as u64;
    }
    Ok(total)
}

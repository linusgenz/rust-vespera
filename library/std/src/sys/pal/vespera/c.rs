#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use core::ffi::{c_char, c_int, c_uint, c_void};

pub type UnitID = u64;
pub type RealmID = u64;
pub type RawFd = c_int;
pub type FILE_HANDLE = u64;

pub type dev_t = u64;
pub type ino_t = u64;
pub type mode_t = u32;
pub type nlink_t = u32;
pub type uid_t = u32;
pub type gid_t = u32;
pub type off_t = i64;
pub type blksize_t = i64;
pub type blkcnt_t = i64;
pub type clockid_t = i32;
pub type pid_t = c_int;

pub const INVALID_HANDLE: FILE_HANDLE = u64::MAX;

const HANDLE_TYPE_DEVICE: u64 = 0x7000000000000000;
pub const HANDLE_STDIN: u64 = HANDLE_TYPE_DEVICE | 0;
pub const HANDLE_STDOUT: u64 = HANDLE_TYPE_DEVICE | 1;
pub const HANDLE_STDERR: u64 = HANDLE_TYPE_DEVICE | 2;

pub const STDIN_FILENO: c_int = 0;
pub const STDOUT_FILENO: c_int = 1;
pub const STDERR_FILENO: c_int = 2;

// --- Allocation & process termination (stdlib.h) ---
unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    pub fn realloc(ptr: *mut c_void, new_size: usize) -> *mut c_void;
    pub fn free(ptr: *mut c_void);
    pub fn posix_memalign(memptr: *mut *mut c_void, alignment: usize, size: usize) -> c_int;
    pub fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;

    pub fn exit(status: c_int) -> !;
    pub fn _Exit(status: c_int) -> !;
    pub fn abort() -> !;

    pub static mut environ: *mut *mut c_char;
    pub fn getenv(name: *const c_char) -> *mut c_char;
    pub fn setenv(name: *const c_char, value: *const c_char, overwrite: c_int) -> c_int;
    pub fn unsetenv(name: *const c_char) -> c_int;

    pub fn realpath(file_name: *const c_char, resolved_name: *mut c_char) -> *mut c_char;
}

// --- Open flags & seek whence (vespera/fcntl.h, fcntl.h) ---
pub const O_RDONLY: c_int = 0x0000;
pub const O_WRONLY: c_int = 0x0001;
pub const O_RDWR: c_int = 0x0002;
pub const O_CREAT: c_int = 0x0040;
pub const O_EXCL: c_int = 0x0080;
pub const O_TRUNC: c_int = 0x0200;
pub const O_APPEND: c_int = 0x0400;
pub const O_NONBLOCK: c_int = 0x0800;
pub const O_DIRECTORY: c_int = 0x2000;
pub const O_CLOEXEC: c_int = 0x80000;

pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;

// --- File stat (vespera/stat.h, sys/stat.h) ---
pub const VSTAT_TYPE_UNKNOWN: u8 = 0;
pub const VSTAT_TYPE_FILE: u8 = 1;
pub const VSTAT_TYPE_DIR: u8 = 2;
pub const VSTAT_TYPE_SYMLINK: u8 = 3;
pub const VSTAT_TYPE_CHARDEV: u8 = 4;
pub const VSTAT_TYPE_BLOCKDEV: u8 = 5;

pub const VSTAT_FLAG_READABLE: u32 = 0x01;
pub const VSTAT_FLAG_WRITABLE: u32 = 0x02;
pub const VSTAT_FLAG_EXEC: u32 = 0x04;
pub const VSTAT_FLAG_VIRTUAL: u32 = 0x08;
pub const VSTAT_FLAG_PERMANENT: u32 = 0x10;

pub const S_IFMT: mode_t = 0o170000;
pub const S_IFSOCK: mode_t = 0o140000;
pub const S_IFLNK: mode_t = 0o120000;
pub const S_IFREG: mode_t = 0o100000;
pub const S_IFBLK: mode_t = 0o060000;
pub const S_IFDIR: mode_t = 0o040000;
pub const S_IFCHR: mode_t = 0o020000;
pub const S_IFIFO: mode_t = 0o010000;

pub const CLOCK_REALTIME: u32 = 0;
pub const CLOCK_MONOTONIC: u32 = 1;
pub const CLOCK_PROCESS_CPUTIME_ID: u32 = 2;
pub const CLOCK_MONOTONIC_RAW: u32 = 4;
pub const CLOCK_BOOTTIME: u32 = 7;
pub const TIMER_ABSTIME: u32 = 1;

#[repr(C)]
#[derive(Debug, Copy, Clone, Default)]
pub struct timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct stat {
    pub st_dev: dev_t,
    pub st_ino: ino_t,
    pub st_mode: mode_t,
    pub st_nlink: nlink_t,
    pub st_uid: uid_t,
    pub st_gid: gid_t,
    pub st_rdev: dev_t,
    pub st_size: off_t,
    pub st_blksize: blksize_t,
    pub st_blocks: blkcnt_t,
    pub st_atime: u64,
    pub st_mtime: u64,
    pub st_ctime: u64,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub v_node_type: u8,
    pub _v_pad: [u8; 3],
    pub v_flags: u32,
    pub v_crtime: u32,
}

const _: () = {
    assert!(core::mem::size_of::<stat>() == 152);
    assert!(core::mem::align_of::<stat>() == 8);
    assert!(core::mem::offset_of!(stat, st_mode) == 16);
    assert!(core::mem::offset_of!(stat, st_size) == 40);
    assert!(core::mem::offset_of!(stat, st_atim) == 88);
    assert!(core::mem::offset_of!(stat, st_mtim) == 104);
    assert!(core::mem::offset_of!(stat, v_node_type) == 136);
    assert!(core::mem::offset_of!(stat, v_crtime) == 144);
};

// --- Directory entries (vespera/dirent.h, dirent.h) ---
pub type dirent_type_t = c_uint;

pub const DT_UNKNOWN: dirent_type_t = 0;
pub const DT_DIR: dirent_type_t = 1;
pub const DT_LNK: dirent_type_t = 2;
pub const DT_CHR: dirent_type_t = 3;
pub const DT_BLK: dirent_type_t = 4;
pub const DT_FIFO: dirent_type_t = 5;
pub const DT_SOCK: dirent_type_t = 6;
pub const DT_EXEC: dirent_type_t = 7;
pub const DT_REG: dirent_type_t = 8;

pub const VFS_NAME_BUF_SIZE: usize = 256;

#[repr(C)]
pub struct DIR {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct dirent {
    pub d_name: [c_char; VFS_NAME_BUF_SIZE],
    pub d_type: dirent_type_t,
}

const _: () = {
    assert!(core::mem::size_of::<dirent>() == 260);
    assert!(core::mem::offset_of!(dirent, d_type) == 256);
};

// --- POSIX File / FS / Pipe I/O (fcntl.h, unistd.h, sys/stat.h, dirent.h) ---
unsafe extern "C" {
    pub fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    pub fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    pub fn pread(fd: c_int, buf: *mut c_void, count: usize, offset: off_t) -> isize;
    pub fn pwrite(fd: c_int, buf: *const c_void, count: usize, offset: off_t) -> isize;
    pub fn lseek(fd: c_int, offset: off_t, whence: c_int) -> off_t;
    pub fn ftruncate(fd: c_int, length: off_t) -> c_int;
    pub fn fsync(fd: c_int) -> c_int;
    pub fn fdatasync(fd: c_int) -> c_int;
    pub fn dup(fd: c_int) -> c_int;
    pub fn dup2(fd: c_int, new_fd: c_int) -> c_int;
    pub fn pipe(fds: *mut c_int) -> c_int;

    pub fn stat(path: *const c_char, buf: *mut stat) -> c_int;
    pub fn fstat(fd: c_int, buf: *mut stat) -> c_int;
    pub fn chmod(path: *const c_char, mode: mode_t) -> c_int;
    pub fn fchmod(fd: c_int, mode: mode_t) -> c_int;

    pub fn opendir(path: *const c_char) -> *mut DIR;
    pub fn readdir(dirp: *mut DIR) -> *mut dirent;
    pub fn closedir(dirp: *mut DIR) -> c_int;

    pub fn mkdir(path: *const c_char, mode: mode_t) -> c_int;
    pub fn rmdir(path: *const c_char) -> c_int;
    pub fn unlink(path: *const c_char) -> c_int;
    pub fn rename(oldpath: *const c_char, newpath: *const c_char) -> c_int;

    pub fn chdir(path: *const c_char) -> c_int;
    pub fn getcwd(buf: *mut c_char, size: usize) -> *mut c_char;

    /// Internal libvesp helper mapping a POSIX fd to its kernel FILE_HANDLE.
    pub fn fd_table_get(fd: c_int) -> FILE_HANDLE;
}

// --- Time (time.h) ---
unsafe extern "C" {
    pub fn clock_gettime(clk_id: clockid_t, ts: *mut timespec) -> c_int;
    pub fn clock_settime(clk_id: clockid_t, ts: *const timespec) -> c_int;
    pub fn nanosleep(req: *const timespec, rem: *mut timespec) -> c_int;
    pub fn clock_nanosleep(
        clk_id: clockid_t,
        flags: c_int,
        req: *const timespec,
        rem: *mut timespec,
    ) -> c_int;
}

// --- Error codes (errno.h) ---
pub const SUCCESS_CODE: i32 = 0;
pub const EPERM: i32 = 1;
pub const ENOENT: i32 = 2;
pub const ESRCH: i32 = 3;
pub const EINTR: i32 = 4;
pub const EIO: i32 = 5;
pub const ENXIO: i32 = 6;
pub const E2BIG: i32 = 7;
pub const ENOEXEC: i32 = 8;
pub const EBADH: i32 = 9;
pub const EBADF: i32 = EBADH;
pub const ECHILD: i32 = 10;
pub const EAGAIN: i32 = 11;
pub const ENOMEM: i32 = 12;
pub const EACCES: i32 = 13;
pub const EFAULT: i32 = 14;
pub const EBUSY: i32 = 16;
pub const EEXIST: i32 = 17;
pub const EXDEV: i32 = 18;
pub const ENODEV: i32 = 19;
pub const ENOTDIR: i32 = 20;
pub const EISDIR: i32 = 21;
pub const EINVAL: i32 = 22;
pub const ENFILE: i32 = 23;
pub const EMFILE: i32 = 24;
pub const ENOTTY: i32 = 25;
pub const ETXTBSY: i32 = 26;
pub const EFBIG: i32 = 27;
pub const ENOSPC: i32 = 28;
pub const ESPIPE: i32 = 29;
pub const EROFS: i32 = 30;
pub const EMLINK: i32 = 31;
pub const EPIPE: i32 = 32;
pub const EDOM: i32 = 33;
pub const ERANGE: i32 = 34;
pub const ENAMETOOLONG: i32 = 36;
pub const ENOLCK: i32 = 37;
pub const ENOSYS: i32 = 38;
pub const ENOTEMPTY: i32 = 39;
pub const ELOOP: i32 = 40;
pub const ENOMSG: i32 = 42;
pub const EOVERFLOW: i32 = 75;
pub const EILSEQ: i32 = 84;
pub const ETIMEDOUT: i32 = 116;
pub const EUNKNOWN: i32 = 1000;
pub const EUNSUPPORTED: i32 = 1001;
pub const EDEADLOCK: i32 = 1002;
pub const EWOULDBLOCK: i32 = EAGAIN;

unsafe extern "C" {
    pub fn strerror(err: c_int) -> *const c_char;
    pub fn __errno_location() -> *mut c_int;
}

// --- Threads / Pthreads / Units / CPU info (pthread.h, unit.h, realm.h, sched.h, vespera/dev/cpuinfo.h) ---
pub type pthread_t = *mut c_void;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pthread_attr_t {
    pub stack_addr: *mut c_void,
    pub stack_size: usize,
    pub guard_size: usize,
    pub detached: c_int,
}

const _: () = {
    assert!(core::mem::size_of::<pthread_attr_t>() == 32);
    assert!(core::mem::align_of::<pthread_attr_t>() == 8);
    assert!(core::mem::offset_of!(pthread_attr_t, stack_addr) == 0);
    assert!(core::mem::offset_of!(pthread_attr_t, stack_size) == 8);
    assert!(core::mem::offset_of!(pthread_attr_t, guard_size) == 16);
    assert!(core::mem::offset_of!(pthread_attr_t, detached) == 24);
};

unsafe extern "C" {
    pub fn pthread_attr_init(attr: *mut pthread_attr_t) -> c_int;
    pub fn pthread_attr_destroy(attr: *mut pthread_attr_t) -> c_int;
    pub fn pthread_attr_setstacksize(attr: *mut pthread_attr_t, stacksize: usize) -> c_int;
    pub fn pthread_create(
        thread: *mut pthread_t,
        attr: *const pthread_attr_t,
        start_routine: extern "C" fn(*mut c_void) -> *mut c_void,
        arg: *mut c_void,
    ) -> c_int;
    pub fn pthread_join(thread: pthread_t, retval: *mut *mut c_void) -> c_int;
    pub fn pthread_detach(thread: pthread_t) -> c_int;

    pub fn spawn_unit(realm_id: RealmID, entry_point: u64, arg_ptr: u64, stack_size: u64) -> UnitID;
    pub fn join_unit(unit_id: UnitID, exit_code_out: *mut c_int) -> i64;
    pub fn get_realm_id() -> RealmID;
    pub fn sched_yield() -> c_int;
    pub fn get_unit_id() -> UnitID;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cpu_info {
    pub vendor: [c_char; 13usize],
    pub brand: [c_char; 49usize],
    pub features: u64,
    pub cores: u8,
    pub total_cores: u8,
}

// --- Futex (futex.h) ---
pub const FUTEX_WAIT: u32 = 0;
pub const FUTEX_WAKE: u32 = 1;
pub const FUTEX_WAKE_ALL: u32 = 2;
pub const FUTEX_ABSTIME: u32 = 256;

unsafe extern "C" {
    pub fn futex_wait(addr: *const u32, expected: u32, timeout: *const timespec) -> c_int;
    pub fn futex_wake(addr: *mut u32, n: u32) -> c_int;
    pub fn futex_wake_all(addr: *mut u32) -> c_int;
    pub fn futex_wait_until(addr: *const u32, expected: u32, deadline: *const timespec) -> c_int;
}

// --- Realms / Process spawning (realm.h, vespera/spawn.h, signal.h) ---
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct spawn_config {
    pub stdin_handle: u64,
    pub stdout_handle: u64,
    pub stderr_handle: u64,
    pub bg_realm: u8,
    pub realm_name: *mut c_char,
    pub uid: u32,
    pub gid: u32,
    pub home: *mut c_char,
}

const _: () = {
    assert!(core::mem::size_of::<spawn_config>() == 56);
    assert!(core::mem::align_of::<spawn_config>() == 8);
    assert!(core::mem::offset_of!(spawn_config, stdin_handle) == 0);
    assert!(core::mem::offset_of!(spawn_config, stdout_handle) == 8);
    assert!(core::mem::offset_of!(spawn_config, stderr_handle) == 16);
    assert!(core::mem::offset_of!(spawn_config, bg_realm) == 24);
    assert!(core::mem::offset_of!(spawn_config, realm_name) == 32);
    assert!(core::mem::offset_of!(spawn_config, uid) == 40);
    assert!(core::mem::offset_of!(spawn_config, gid) == 44);
    assert!(core::mem::offset_of!(spawn_config, home) == 48);
};

pub type spawn_config_t = spawn_config;

pub const WAIT_FLAG_NONE: u32 = 0;
pub const WAIT_FLAG_NOHANG: u32 = 1;

unsafe extern "C" {
    pub fn spawn_realm(
        path_ptr: *const c_char,
        argv: *const *mut c_char,
        envp: *const *mut c_char,
        cfg: *mut spawn_config_t,
    ) -> RealmID;
    pub fn exit_realm(realm_id: RealmID, code: u64) -> i64;
    pub fn wait_realm(realm_id: RealmID, status: *mut c_int, flags: u32) -> c_int;
    pub fn kill(pid: c_int, signum: c_int) -> c_int;
}

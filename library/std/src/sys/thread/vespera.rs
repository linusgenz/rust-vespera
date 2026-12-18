// thread/vespera.rs

use crate::ffi::{CStr, c_void};
use crate::io;
use crate::mem::{DropGuard, ManuallyDrop, MaybeUninit};
use crate::num::NonZero;
use crate::ptr;
use crate::sys::pal::c;
use crate::thread::ThreadInit;
use crate::time::Duration;

pub const DEFAULT_MIN_STACK_SIZE: usize = 2 * 1024 * 1024; // 2 MiB
const KERNEL_MIN_STACK_SIZE: usize = 16 * 1024; // 16 KiB (sys_unit_spawn MIN_STACK_SIZE)

pub struct Thread {
    id: c::pthread_t,
}

unsafe impl Send for Thread {}
unsafe impl Sync for Thread {}

impl Thread {
    pub unsafe fn new(stack: usize, init: Box<ThreadInit>) -> io::Result<Thread> {
        extern "C" fn thread_start(arg: *mut c_void) -> *mut c_void {
            unsafe {
                let init = Box::from_raw(arg as *mut ThreadInit);
                let rust_start = init.init();
                rust_start();
            }
            ptr::null_mut()
        }

        let mut attr = MaybeUninit::<c::pthread_attr_t>::uninit();
        assert_eq!(unsafe { c::pthread_attr_init(attr.as_mut_ptr()) }, 0);
        let mut attr = DropGuard::new(&mut attr, |attr| {
            assert_eq!(unsafe { c::pthread_attr_destroy(attr.as_mut_ptr()) }, 0);
        });

        if stack > 0 {
            let stack_size = stack.max(KERNEL_MIN_STACK_SIZE);
            let ret = unsafe { c::pthread_attr_setstacksize(attr.as_mut_ptr(), stack_size) };
            if ret != 0 {
                return Err(io::Error::from_raw_os_error(ret));
            }
        }

        let data = Box::into_raw(init);
        let mut native: c::pthread_t = ptr::null_mut();
        let ret = unsafe {
            c::pthread_create(&mut native, attr.as_ptr(), thread_start, data as *mut c_void)
        };

        if ret != 0 {
            drop(unsafe { Box::from_raw(data) });
            return Err(io::Error::from_raw_os_error(ret));
        }

        Ok(Thread { id: native })
    }

    pub fn join(self) {
        let id = self.into_id();
        let ret = unsafe { c::pthread_join(id, ptr::null_mut()) };
        assert!(ret == 0, "pthread_join failed: {}", io::Error::from_raw_os_error(ret));
    }

    pub fn id(&self) -> c::pthread_t {
        self.id
    }

    pub fn into_id(self) -> c::pthread_t {
        ManuallyDrop::new(self).id
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        let ret = unsafe { c::pthread_detach(self.id) };
        debug_assert_eq!(ret, 0);
    }
}

pub fn available_parallelism() -> io::Result<NonZero<usize>> {
    unsafe {
        let path = b"/dev/cpuinfo\0";

        let fd = c::open(path.as_ptr() as *const _, c::O_RDONLY);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }

        let mut info = MaybeUninit::<c::cpu_info>::uninit();

        let ret = c::read(
            fd,
            info.as_mut_ptr() as *mut c_void,
            core::mem::size_of::<c::cpu_info>(),
        );

        let saved_err = if ret < 0 { Some(io::Error::last_os_error()) } else { None };
        c::close(fd);

        if let Some(err) = saved_err {
            return Err(err);
        }
        if ret as usize != core::mem::size_of::<c::cpu_info>() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "short read"));
        }

        let info = info.assume_init();

        let cores = info.cores as usize;

        NonZero::new(cores)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "zero cores"))
    }
}

pub fn current_os_id() -> Option<u64> {
    Some(unsafe { c::get_unit_id() })
}

pub fn yield_now() {
    unsafe {
        c::sched_yield();
    }
}

pub fn set_name(_name: &CStr) {
    // TODO: sys_set_unit_name Syscall implementieren wenn gewünscht
}

pub fn sleep(dur: Duration) {
    use crate::sys::pal::c::timespec;

    let ts = timespec {
        tv_sec: dur.as_secs() as i64,
        tv_nsec: dur.subsec_nanos() as i64,
    };

    unsafe {
        c::nanosleep(&ts, ptr::null_mut());
    }
}

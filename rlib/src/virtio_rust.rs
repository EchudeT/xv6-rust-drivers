// example
const BSIZE: usize = 1024;

#[repr(C)]
pub struct Spinlock {
    locked: u32,
    name: *const u8,
    cpu: *mut usize,
}

#[repr(C)]
pub struct SleepLock {
  locked: u32,       // Is the lock held?
  lk: Spinlock, // spinlock protecting this sleep lock

  // For debugging:
  name: *const u8,        // Name of lock.
  pid: i32,           // Process holding lock
}

#[repr(C)]
pub struct Buf {
  pub valid: i32,   // has data been read from disk?
  pub disk: i32,    // does disk "own" buf?
  pub dev: u32,
  pub blockno: u32,
  pub lock: SleepLock,
  pub refcnt: u32,
  pub prev: *mut Buf, // LRU cache list
  pub next: *mut Buf,
  pub data: [u8; BSIZE],
}


#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_virtio_disk_init() {
    panic!("r_virtio_disk_init not implemented")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_virtio_disk_rw(_b: *mut Buf, _write: i32) {
    panic!("r_virtio_disk_rw not implemented")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_virtio_disk_intr() {
    panic!("r_virtio_disk_intr not implemented")
}
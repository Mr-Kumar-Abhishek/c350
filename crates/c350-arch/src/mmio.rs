use core::marker::PhantomData;
use core::ptr::{read_volatile, write_volatile};

/// Volatile read-only memory-mapped register.
#[repr(transparent)]
pub struct ReadOnly<T> {
    addr: usize,
    _marker: PhantomData<*const T>,
}

impl<T: Copy> ReadOnly<T> {
    pub const fn new(addr: usize) -> Self {
        Self {
            addr,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn read(&self) -> T {
        unsafe { read_volatile(self.addr as *const T) }
    }
}

/// Volatile write-only memory-mapped register.
#[repr(transparent)]
pub struct WriteOnly<T> {
    addr: usize,
    _marker: PhantomData<*mut T>,
}

impl<T: Copy> WriteOnly<T> {
    pub const fn new(addr: usize) -> Self {
        Self {
            addr,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn write(&self, val: T) {
        unsafe { write_volatile(self.addr as *mut T, val) }
    }
}

/// Volatile read-write memory-mapped register.
#[repr(transparent)]
pub struct ReadWrite<T> {
    addr: usize,
    _marker: PhantomData<*mut T>,
}

impl<T: Copy> ReadWrite<T> {
    pub const fn new(addr: usize) -> Self {
        Self {
            addr,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn read(&self) -> T {
        unsafe { read_volatile(self.addr as *const T) }
    }

    #[inline(always)]
    pub unsafe fn write(&self, val: T) {
        unsafe { write_volatile(self.addr as *mut T, val) }
    }

    #[inline(always)]
    pub unsafe fn modify<F>(&self, f: F)
    where
        F: FnOnce(T) -> T,
    {
        let v = unsafe { self.read() };
        unsafe { self.write(f(v)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mmio_read_write_roundtrip() {
        let mut backing: u32 = 0x1234_5678;
        let ptr = (&mut backing as *mut u32) as usize;
        let rw = ReadWrite::<u32>::new(ptr);
        unsafe {
            assert_eq!(rw.read(), 0x1234_5678);
            rw.modify(|v| v ^ 0x0000_FFFF);
            assert_eq!(rw.read(), 0x1234_A987);
        }
    }
}

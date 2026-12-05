//! A counting global allocator: every request is forwarded to the system allocator unchanged and
//! the live heap is tracked, so a test can measure what a structure HOLDS (bytes still allocated),
//! not what the OS reports for the whole process. A test binary installs it with
//! `#[global_allocator] static A: ctxroute_sys::alloc::Counting = ctxroute_sys::alloc::Counting;`.
//! WARNING: never install it in the shipped binary: one atomic per allocation is a cost the
//! daemon has no reason to pay.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

pub struct Counting;

static LIVE: AtomicIsize = AtomicIsize::new(0);
static BLOCKS: AtomicIsize = AtomicIsize::new(0);

/// Allocations currently live through `Counting`.
pub fn live_blocks() -> isize {
    BLOCKS.load(Ordering::Relaxed)
}

/// Bytes currently allocated through `Counting` (0 when it is not the global allocator).
pub fn live_bytes() -> isize {
    LIVE.load(Ordering::Relaxed)
}

// SAFETY: each method forwards its exact arguments to `System`, which upholds the GlobalAlloc
// contract; the counter is a side effect that never touches the memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        BLOCKS.fetch_add(1, Ordering::Relaxed);
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        // SAFETY: same layout the caller handed us.
        unsafe { System.alloc(l) }
    }

    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        BLOCKS.fetch_add(1, Ordering::Relaxed);
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        // SAFETY: same layout the caller handed us.
        unsafe { System.alloc_zeroed(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        BLOCKS.fetch_sub(1, Ordering::Relaxed);
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        // SAFETY: `p` was allocated by `System` with `l`, as the caller guarantees.
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        LIVE.fetch_add(n as isize - l.size() as isize, Ordering::Relaxed);
        // SAFETY: `p`/`l` come from `System` as the caller guarantees; `n` is the caller's.
        unsafe { System.realloc(p, l, n) }
    }
}

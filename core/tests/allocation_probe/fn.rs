use super::*;

thread_local! {
    static ALLOC_ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<u64> = const { Cell::new(0) };
    static ALLOC_BYTES: Cell<u64> = const { Cell::new(0) };
}

struct AllocationProbe;

#[global_allocator]
static ALLOCATION_PROBE: AllocationProbe = AllocationProbe;

unsafe impl alloc::GlobalAlloc for AllocationProbe {
    unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
        let ptr: *mut u8 = unsafe { alloc::System.alloc(layout) };
        if !ptr.is_null() && ALLOC_ACTIVE.with(|active: &Cell<bool>| active.get()) {
            ALLOC_COUNT.with(|count: &Cell<u64>| count.set(count.get() + 1));
            ALLOC_BYTES.with(|bytes: &Cell<u64>| bytes.set(bytes.get() + layout.size() as u64));
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: alloc::Layout) -> *mut u8 {
        let ptr: *mut u8 = unsafe { alloc::System.alloc_zeroed(layout) };
        if !ptr.is_null() && ALLOC_ACTIVE.with(|active: &Cell<bool>| active.get()) {
            ALLOC_COUNT.with(|count: &Cell<u64>| count.set(count.get() + 1));
            ALLOC_BYTES.with(|bytes: &Cell<u64>| bytes.set(bytes.get() + layout.size() as u64));
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: alloc::Layout) {
        unsafe { alloc::System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: alloc::Layout, new_size: usize) -> *mut u8 {
        let next: *mut u8 = unsafe { alloc::System.realloc(ptr, layout, new_size) };
        if !next.is_null() && ALLOC_ACTIVE.with(|active: &Cell<bool>| active.get()) {
            ALLOC_COUNT.with(|count: &Cell<u64>| count.set(count.get() + 1));
            ALLOC_BYTES.with(|bytes: &Cell<u64>| bytes.set(bytes.get() + new_size as u64));
        }
        next
    }
}

pub(crate) fn begin_allocations() {
    ALLOC_COUNT.with(|count: &Cell<u64>| count.set(0));
    ALLOC_BYTES.with(|bytes: &Cell<u64>| bytes.set(0));
    ALLOC_ACTIVE.with(|active: &Cell<bool>| active.set(true));
}

pub(crate) fn end_allocations() -> (u64, u64) {
    ALLOC_ACTIVE.with(|active: &Cell<bool>| active.set(false));
    (ALLOC_COUNT.with(Cell::get), ALLOC_BYTES.with(Cell::get))
}

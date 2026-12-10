mod r#fn;

struct VirtualListAllocator;

type VirtualListHarness = (
    App,
    Signal<f32>,
    EuvVirtualListHandle,
    Rc<Cell<usize>>,
    Rc<RefCell<HashMap<usize, NodeId>>>,
);

thread_local! {
    static ALLOCATION_TRACKING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATION_COUNT: Cell<usize> = const { Cell::new(0) };
}

fn record_allocation() {
    let tracking: bool = ALLOCATION_TRACKING.with(Cell::get);
    if tracking {
        ALLOCATION_COUNT.with(|count: &Cell<usize>| count.set(count.get() + 1));
    }
}

unsafe impl GlobalAlloc for VirtualListAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_allocation();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_allocation();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_allocation();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static VIRTUAL_LIST_ALLOCATOR: VirtualListAllocator = VirtualListAllocator;

fn begin_allocation_tracking() {
    ALLOCATION_COUNT.with(|count: &Cell<usize>| count.set(0));
    ALLOCATION_TRACKING.with(|tracking: &Cell<bool>| tracking.set(true));
}

fn end_allocation_tracking() -> usize {
    ALLOCATION_TRACKING.with(|tracking: &Cell<bool>| tracking.set(false));
    ALLOCATION_COUNT.with(Cell::get)
}

use super::*;

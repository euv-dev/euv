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
    static ALLOCATION_SIZES: RefCell<[usize; 256]> = const { RefCell::new([0; 256]) };
}

fn record_allocation(size: usize) {
    ALLOCATION_TRACKING.with(|tracking: &Cell<bool>| {
        if tracking.get() {
            ALLOCATION_COUNT.with(|count: &Cell<usize>| {
                let index: usize = count.get();
                count.set(index + 1);
                if index < 256 {
                    ALLOCATION_SIZES
                        .with(|sizes: &RefCell<[usize; 256]>| sizes.borrow_mut()[index] = size);
                }
            });
        }
    });
}

unsafe impl GlobalAlloc for VirtualListAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_allocation(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_allocation(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_allocation(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static VIRTUAL_LIST_ALLOCATOR: VirtualListAllocator = VirtualListAllocator;

pub(super) fn begin_allocation_tracking() {
    ALLOCATION_COUNT.with(|count: &Cell<usize>| count.set(0));
    ALLOCATION_SIZES.with(|sizes: &RefCell<[usize; 256]>| *sizes.borrow_mut() = [0; 256]);
    ALLOCATION_TRACKING.with(|tracking: &Cell<bool>| tracking.set(true));
}

pub(super) fn tracked_allocation_sizes() -> [usize; 256] {
    ALLOCATION_SIZES.with(|sizes: &RefCell<[usize; 256]>| *sizes.borrow())
}

pub(super) fn end_allocation_tracking() -> usize {
    ALLOCATION_TRACKING.with(|tracking: &Cell<bool>| tracking.set(false));
    ALLOCATION_COUNT.with(Cell::get)
}

use super::*;

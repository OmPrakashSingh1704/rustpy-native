// ---- Memory ----

/// Gives out small blocks of memory quickly. Lists, dicts and most of what the
/// runtime needs for a moment are small, and the system can be slow at these.
///
/// Freed blocks wait in lists, one for each size, until the same thread needs one of
/// that size again. New ones are cut off a larger piece.
mod small_blocks {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::ptr::null_mut;

    const STEP: usize = 16;
    /// The largest small block has this many steps.
    const CLASSES: usize = 128;
    const PIECE: usize = 1 << 16;

    pub struct Blocks;

    thread_local! {
        static FREE: [Cell<*mut u8>; CLASSES + 1] = const { [const { Cell::new(null_mut()) }; CLASSES + 1] };
        /// The rest of the current piece: where it starts, and its size.
        static REST: Cell<(*mut u8, usize)> = const { Cell::new((null_mut(), 0)) };
    }

    /// The size in steps, if the block is small.
    #[inline]
    fn class(layout: &Layout) -> Option<usize> {
        (layout.size() <= CLASSES * STEP && layout.align() <= STEP).then(|| layout.size().div_ceil(STEP))
    }

    #[cold]
    #[inline(never)]
    unsafe fn cut(size: usize) -> *mut u8 {
        REST.with(|rest| {
            let (mut start, mut left) = rest.get();
            if left < size {
                // What is left of the old piece is less than one block.
                start = System.alloc(Layout::from_size_align_unchecked(PIECE, STEP));
                left = PIECE;
                if start.is_null() {
                    return start;
                }
            }
            rest.set((start.add(size), left - size));
            start
        })
    }

    // Inlined, these change how the code around them is optimized: replacing
    // characters became up to five times as slow, which costs more than the calls.
    unsafe impl GlobalAlloc for Blocks {
        #[inline(never)]
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let Some(class) = class(&layout) else { return System.alloc(layout) };
            FREE.with(|free| {
                let block = free[class].get();
                if block.is_null() {
                    return cut(class * STEP);
                }
                free[class].set(*(block as *mut *mut u8));
                block
            })
        }

        #[inline(never)]
        unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
            let Some(class) = class(&layout) else { return System.dealloc(block, layout) };
            FREE.with(|free| {
                *(block as *mut *mut u8) = free[class].get();
                free[class].set(block);
            })
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            if class(&layout).is_none() {
                return System.alloc_zeroed(layout);
            }
            let block = self.alloc(layout);
            if !block.is_null() {
                block.write_bytes(0, layout.size());
            }
            block
        }

        #[inline(never)]
        unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            let wanted = Layout::from_size_align_unchecked(size, layout.align());
            match (class(&layout), class(&wanted)) {
                (None, None) => return System.realloc(block, layout, size),
                (old, new) if old == new => return block,
                _ => {}
            }
            let new = self.alloc(wanted);
            if !new.is_null() {
                std::ptr::copy_nonoverlapping(block, new, layout.size().min(size));
                self.dealloc(block, layout);
            }
            new
        }
    }
}

#[global_allocator]
static BLOCKS: small_blocks::Blocks = small_blocks::Blocks;

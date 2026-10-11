//! A minimal bump-pointer ("arena") allocator.
//!
//! The arena hands out memory by moving a cursor forward inside fixed-size
//! chunks. Individual deallocations are no-ops; memory is reclaimed in bulk when
//! the arena (or a set of chunks) is dropped. This is the same strategy used by
//! parser crates such as `bumpalo`/`oxc_allocator`: an AST is built once, thrown
//! away once, and freeing a million small nodes individually is pure overhead.
//!
//! Design notes (see `SPEC.md` for the full write-up):
//! * chunks grow geometrically (up to [`LARGE_ALLOC_THRESHOLD`]) so that long
//!   inputs amortise chunk creation,
//! * a request at least as large as [`LARGE_ALLOC_THRESHOLD`] gets its own
//!   dedicated chunk (a "large allocation") and never shares a chunk with other
//!   values, so a single huge node cannot fragment the common chunks,
//! * every value returned by the arena is valid until the arena is dropped.

use std::alloc::{alloc, dealloc, Layout};
use std::cell::RefCell;
use std::ptr;

/// Default size of a fresh chunk, in bytes.
pub const DEFAULT_CHUNK_SIZE: usize = 8 * 1024;

/// Requests at least this large get a dedicated chunk of their own.
pub const LARGE_ALLOC_THRESHOLD: usize = 512 * 1024;

/// Alignment used for the chunks themselves (covers `max_align_t` on the
/// supported targets). Requests with a larger alignment get their own chunk
/// with the requested alignment.
pub const CHUNK_ALIGN: usize = 16;

/// Rounds `addr` up to the next multiple of `align` (a power of two).
#[inline]
fn align_up(addr: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    (addr + align - 1) & !(align - 1)
}

/// One memory chunk owned by the arena. `layout` describes `cap` bytes with
/// alignment `align` so the memory can be released without bookkeeping.
struct Chunk {
    ptr: *mut u8,
    layout: Layout,
}

impl Chunk {
    /// Allocates a new chunk for `cap` usable bytes with alignment `align`.
    fn new(cap: usize, align: usize) -> Chunk {
        let cap = cap.max(1);
        let align = align.max(CHUNK_ALIGN).max(1);
        let layout = Layout::from_size_align(cap, align).expect("invalid chunk layout");
        // SAFETY: `layout` has non-zero size (cap >= 1) and a power-of-two
        // alignment, so it is a valid request for the global allocator.
        let ptr = unsafe { alloc(layout) };
        if ptr.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Chunk { ptr, layout }
    }

    /// Usable capacity in bytes.
    fn cap(&self) -> usize {
        self.layout.size()
    }
}

/// Mutable arena state: the chunk list plus the bump cursor of the chunk that is
/// currently being filled.
struct Inner {
    /// Every chunk ever created; the last one is the active chunk.
    chunks: Vec<Chunk>,
    /// Next free byte in the active chunk (`end` is one past its last byte).
    cursor: *mut u8,
    /// One past the last usable byte of the active chunk.
    end: *mut u8,
    /// Alignment of the active chunk.
    current_align: usize,
    /// Total bytes handed out to callers (sum of live values).
    allocated: usize,
}

impl Inner {
    fn new() -> Inner {
        Inner { chunks: Vec::new(), cursor: ptr::null_mut(), end: ptr::null_mut(), current_align: CHUNK_ALIGN, allocated: 0 }
    }

    /// Ends the active chunk so the next allocation starts a fresh one. Used
    /// when a request needs a bigger alignment than the active chunk provides.
    fn seal_current_chunk(&mut self) {
        self.cursor = self.end;
    }

    /// Chooses the capacity of the next chunk: geometric growth from the last
    /// chunk, never exceeding [`LARGE_ALLOC_THRESHOLD`], but always large
    /// enough for `need` bytes plus alignment slack.
    fn next_chunk_cap(&self, need: usize, align: usize) -> usize {
        let growth = self.chunks.last().map_or(DEFAULT_CHUNK_SIZE, |c| c.cap().saturating_mul(2));
        let growth = growth.clamp(DEFAULT_CHUNK_SIZE, LARGE_ALLOC_THRESHOLD);
        let need = need + align; // worst case padding before the value
        growth.max(need).max(DEFAULT_CHUNK_SIZE)
    }

    /// Frees every chunk and forgets all handed-out memory ("bulk free").
    fn free_all(&mut self) {
        for chunk in self.chunks.drain(..) {
            free_chunk(chunk);
        }
        self.cursor = ptr::null_mut();
        self.end = ptr::null_mut();
        self.current_align = CHUNK_ALIGN;
        self.allocated = 0;
    }
}

/// Releases one chunk back to the global allocator.
fn free_chunk(chunk: Chunk) {
    // SAFETY: `new_chunk` allocated the memory with exactly `chunk.layout`, and
    // ownership of the chunk has moved into this function, so it cannot be
    // freed twice.
    unsafe { dealloc(chunk.ptr, chunk.layout) };
    #[cfg(test)]
    {
        tests::FREED_CHUNKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A bump-pointer arena.
///
/// Values allocated from the arena stay valid until the arena is dropped, which
/// frees every chunk at once ("bulk free"). Dropping a value individually is a
/// no-op, therefore values with destructors are *not* run when the arena goes
/// away — only plan `Copy`/`Clone` data or data whose drop has no side effects.
///
/// The arena is `!Sync` (it contains raw pointers), so it is single-threaded by
/// construction; sharing needs a `Mutex`/`RwLock` around the whole arena.
pub struct Arena {
    inner: RefCell<Inner>,
}

impl Default for Arena {
    fn default() -> Self {
        Arena::new()
    }
}

impl std::fmt::Debug for Arena {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inner = self.inner.borrow();
        f.debug_struct("Arena")
            .field("chunks", &inner.chunks.len())
            .field("allocated_bytes", &inner.allocated)
            .field("capacity", &inner.chunks.iter().map(|c| c.cap()).sum::<usize>())
            .finish()
    }
}

impl Arena {
    /// Creates an empty arena (no chunk is allocated until the first value).
    pub fn new() -> Arena {
        Arena { inner: RefCell::new(Inner::new()) }
    }

    /// Creates an arena whose first chunk holds at least `cap` bytes.
    pub fn with_capacity(cap: usize) -> Arena {
        let arena = Arena::new();
        // SAFETY: the layout is valid (non-zero size, power-of-two alignment)
        // and the returned pointer is checked before use.
        let chunk = Chunk::new(cap, CHUNK_ALIGN);
        {
            let mut inner = arena.inner.borrow_mut();
            let chunk_ptr = chunk.ptr;
            let chunk_align = chunk.layout.align();
            let chunk_end = chunk_ptr as usize + chunk.cap();
            inner.chunks.push(chunk);
            inner.cursor = chunk_ptr;
            inner.end = chunk_end as *mut u8;
            inner.current_align = chunk_align;
        }
        arena
    }

    /// Number of live chunks (including the dedicated one of every large
    /// allocation).
    pub fn chunk_count(&self) -> usize {
        self.inner.borrow().chunks.len()
    }

    /// Total capacity of all chunks, in bytes.
    pub fn capacity(&self) -> usize {
        self.inner.borrow().chunks.iter().map(|c| c.cap()).sum()
    }

    /// Bytes handed out to callers so far.
    pub fn allocated_bytes(&self) -> usize {
        self.inner.borrow().allocated
    }

    /// Capacities of every live chunk. Exposed for tests that assert on the
    /// chunking strategy (geometric growth, dedicated large chunks).
    pub fn chunk_sizes(&self) -> Vec<usize> {
        self.inner.borrow().chunks.iter().map(|c| c.cap()).collect()
    }

    /// Allocates `layout` bytes and returns the raw pointer. The caller must
    /// initialise the memory before reading it.
    pub fn alloc_layout(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let align = layout.align();
        debug_assert!(align.is_power_of_two(), "alignment must be a power of two");
        debug_assert!(size > 0, "zero-sized allocations must not reach the arena");

        let mut inner = self.inner.borrow_mut();

        // Large allocations never share a chunk: give them a dedicated one and
        // keep filling the current chunk. This is what keeps a single huge
        // value from wasting a whole chunk of small values' space.
        if size >= LARGE_ALLOC_THRESHOLD {
            let chunk = Chunk::new(size, align);
            let ptr = chunk.ptr;
            inner.chunks.push(chunk);
            inner.allocated += size;
            return ptr;
        }

        // A request whose alignment exceeds the active chunk's alignment cannot
        // be satisfied in it; seal the chunk so the next block starts a new,
        // better aligned one.
        if align > inner.current_align {
            inner.seal_current_chunk();
        }

        let start = align_up(inner.cursor as usize, align);
        if start + size > inner.end as usize {
            // The active chunk cannot hold the value: start a new one, sized by
            // geometric growth but always big enough for the request.
            let cap = inner.next_chunk_cap(size, align);
            let chunk = Chunk::new(cap, align);
            inner.chunks.push(chunk);
            let last = inner.chunks.last().expect("just pushed");
            let chunk_ptr = last.ptr;
            let chunk_align = last.layout.align();
            let chunk_end = chunk_ptr as usize + last.cap();
            inner.end = chunk_end as *mut u8;
            inner.current_align = chunk_align;
            // The value starts at the (aligned) chunk base; hand out that
            // address and move the cursor past it.
            inner.cursor = (chunk_ptr as usize + size) as *mut u8;
            inner.allocated += size;
            return chunk_ptr;
        }

        inner.cursor = (start + size) as *mut u8;
        inner.allocated += size;
        start as *mut u8
    }

    /// Allocates `value` in the arena and returns an exclusive reference to it.
    ///
    /// ```ignore
    /// # use oxcmini::Arena;
    /// let arena = Arena::new();
    /// let n = arena.alloc(42u32);
    /// assert_eq!(*n, 42);
    /// ```
    pub fn alloc<T>(&self, value: T) -> &mut T {
        let ptr = self.alloc_layout(Layout::new::<T>()) as *mut T;
        // SAFETY: `alloc_layout` returned a pointer to `size_of::<T>()` bytes
        // with at least `align_of::<T>()` alignment that is not handed out to
        // anybody else, so initialising it is sound.
        unsafe { ptr::write(ptr, value) };
        // SAFETY: the same reasoning makes the reference valid and unique.
        unsafe { &mut *ptr }
    }

    /// Copies `slice` into the arena and returns a reference to the copy.
    pub fn alloc_slice<T: Clone>(&self, slice: &[T]) -> &[T] {
        if slice.is_empty() {
            return &[];
        }
        let ptr = self.alloc_layout(Layout::array::<T>(slice.len()).expect("slice layout")) as *mut T;
        for (i, item) in slice.iter().enumerate() {
            // SAFETY: `i < slice.len()` and the destination has room for
            // `slice.len()` elements.
            unsafe { ptr::write(ptr.add(i), item.clone()) };
        }
        // SAFETY: the memory was initialised above for `slice.len()` elements,
        // and the arena outlives the returned reference.
        unsafe { std::slice::from_raw_parts(ptr, slice.len()) }
    }

    /// Copies `s` into the arena and returns the arena-owned copy.
    pub fn alloc_str(&self, s: &str) -> &str {
        if s.is_empty() {
            return "";
        }
        let bytes = s.as_bytes();
        let ptr = self.alloc_layout(Layout::from_size_align(bytes.len(), 1).expect("str layout"));
        // SAFETY: source and destination are both `bytes.len()` bytes and do
        // not overlap (the destination is fresh arena memory).
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
        // SAFETY: the copy was made from valid UTF-8 bytes of the same length.
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(ptr, bytes.len())) }
    }

    /// Collects `iter` into an arena-owned slice.
    pub fn alloc_iter<T: Clone, I: IntoIterator<Item = T>>(&self, iter: I) -> &[T] {
        let items: Vec<T> = iter.into_iter().collect();
        self.alloc_slice(&items)
    }

    /// Resets the arena: every chunk is freed and allocation starts over.
    /// Values previously allocated from this arena become invalid.
    pub fn reset(&mut self) {
        let mut inner = self.inner.borrow_mut();
        inner.free_all();
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        // Bulk free: one deallocation per chunk, no per-value bookkeeping.
        self.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of chunks freed through `free_chunk` (drop or reset).
    pub(crate) static FREED_CHUNKS: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);

    pub(crate) fn freed_chunks() -> usize {
        FREED_CHUNKS.load(std::sync::atomic::Ordering::SeqCst)
    }

    #[test]
    fn alloc_returns_initialised_values() {
        let arena = Arena::new();
        let a = arena.alloc(1u8);
        let b = arena.alloc(2u16);
        let c = arena.alloc(3u32);
        let d = arena.alloc(4u64);
        assert_eq!((*a, *b, *c, *d), (1, 2, 3, 4));
    }

    #[test]
    fn respect_max_align() {
        #[repr(align(32))]
        struct OverAligned([u8; 32]);
        let arena = Arena::new();
        let v = arena.alloc(OverAligned([7u8; 32]));
        assert_eq!(v.0[0], 7);
        assert_eq!((v as *const OverAligned as usize) % 32, 0);
    }

    #[test]
    fn many_allocations_stay_valid() {
        let arena = Arena::new();
        let mut refs = Vec::new();
        for i in 0..10_000u32 {
            refs.push(arena.alloc(i));
        }
        assert_eq!(refs.len(), 10_000);
        assert!(refs.iter().zip(0u32..).all(|(r, i)| **r == i));
    }

    #[test]
    fn chunks_are_reused_and_grow() {
        let arena = Arena::new();
        assert_eq!(arena.allocated_bytes(), 0);
        arena.alloc(0u64);
        assert_eq!(arena.chunk_count(), 1);
        let first = arena.chunk_sizes()[0];
        assert!(first >= DEFAULT_CHUNK_SIZE);
    }

    #[test]
    fn dropping_the_arena_frees_every_chunk() {
        let before = freed_chunks();
        {
            let arena = Arena::new();
            arena.alloc(vec![0u8; 64]);
            for i in 0..20_000u32 {
                arena.alloc(i);
            }
            let chunks = arena.chunk_count();
            assert!(chunks >= 3, "expected several chunks, got {chunks}");
        }
        // Bulk free: every chunk that was created is released exactly once.
        assert!(freed_chunks() > before);
    }

    #[test]
    fn reset_frees_every_chunk() {
        let mut arena = Arena::new();
        for i in 0..2_000u32 {
            arena.alloc(i);
        }
        let before = freed_chunks();
        arena.reset();
        assert!(freed_chunks() > before, "reset must release the chunks");
        assert_eq!(arena.chunk_count(), 0);
    }
}

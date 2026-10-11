//! Arena allocator tests: alignment, chunking, large allocations and bulk free.

use oxcmini::arena::{CHUNK_ALIGN, DEFAULT_CHUNK_SIZE, LARGE_ALLOC_THRESHOLD};
use oxcmini::Arena;

#[test]
fn allocates_values_of_every_alignment() {
    let arena = Arena::new();
    let a = arena.alloc(1u8);
    let b = arena.alloc(2u16);
    let c = arena.alloc(3u32);
    let d = arena.alloc(4u64);
    let e = arena.alloc(5u128);
    assert_eq!((*a, *b, *c, *d, *e), (1, 2, 3, 4, 5));

    assert_eq!(a as *const u8 as usize % std::mem::align_of::<u8>(), 0);
    assert_eq!(b as *const u16 as usize % std::mem::align_of::<u16>(), 0);
    assert_eq!(c as *const u32 as usize % std::mem::align_of::<u32>(), 0);
    assert_eq!(d as *const u64 as usize % std::mem::align_of::<u64>(), 0);
    assert_eq!(e as *const u128 as usize % std::mem::align_of::<u128>(), 0);
}

#[test]
fn over_aligned_requests_are_honoured() {
    #[repr(align(64))]
    struct OverAligned {
        bytes: [u8; 64],
    }

    let arena = Arena::new();
    let value = arena.alloc(OverAligned { bytes: [0xAB; 64] });
    assert_eq!(value.bytes[63], 0xAB);
    assert_eq!(value as *const OverAligned as usize % 64, 0);
}

#[test]
fn mixed_alignments_do_not_corrupt_each_other() {
    #[repr(C, align(32))]
    struct Block32 {
        a: u64,
        b: [u8; 32],
    }

    let arena = Arena::new();
    let mut refs: Vec<&Block32> = Vec::new();
    let mut scalars: Vec<&u64> = Vec::new();
    for round in 0..256u64 {
        refs.push(arena.alloc(Block32 { a: round, b: [round as u8; 32] }));
        scalars.push(arena.alloc(round));
    }
    for (index, block) in refs.iter().enumerate() {
        let round = index as u64;
        assert_eq!(block.a, round);
        assert_eq!(block.b[31], round as u8);
    }
    for (index, value) in scalars.iter().enumerate() {
        assert_eq!(**value, index as u64);
    }
}

#[test]
fn chunking_starts_new_chunks_when_the_first_one_fills() {
    let arena = Arena::new();
    let mut refs = Vec::new();
    // The first chunk is 8 KiB, so 2000 * 8 bytes certainly overflow it.
    for i in 0..2_000u64 {
        refs.push(arena.alloc(i));
    }
    assert!(arena.chunk_count() >= 2, "expected at least two chunks");
    assert_eq!(arena.chunk_sizes()[0], DEFAULT_CHUNK_SIZE);
    assert_eq!(arena.allocated_bytes(), 2_000 * 8);
    for (index, reference) in refs.iter().enumerate() {
        assert_eq!(**reference, index as u64);
    }
}

#[test]
fn chunk_sizes_grow_geometrically() {
    let arena = Arena::new();
    for i in 0..20_000u32 {
        arena.alloc(i);
    }
    let sizes = arena.chunk_sizes();
    assert!(sizes.len() >= 2);
    assert_eq!(sizes[0], DEFAULT_CHUNK_SIZE);
    for pair in sizes.windows(2) {
        assert!(pair[1] >= pair[0], "chunks must not shrink: {sizes:?}");
    }
}

#[test]
fn large_allocations_get_their_own_chunk() {
    let arena = Arena::new();
    arena.alloc(1u32);
    assert_eq!(arena.chunk_count(), 1);

    let big = arena.alloc_slice(&vec![0x5Au8; LARGE_ALLOC_THRESHOLD + 1]);
    assert_eq!(big.len(), LARGE_ALLOC_THRESHOLD + 1);
    assert_eq!(big[0], 0x5A);
    assert_eq!(big[LARGE_ALLOC_THRESHOLD], 0x5A);

    let sizes = arena.chunk_sizes();
    assert_eq!(sizes.len(), 2, "the large allocation must not reuse the small chunk");
    assert!(sizes[1] >= LARGE_ALLOC_THRESHOLD + 1);

    // The dedicated chunk is not used for anything else.
    let after = arena.alloc(7u8);
    assert_eq!(*after, 7);
    assert_eq!(arena.chunk_count(), 2);
}

#[test]
fn large_allocations_carry_any_alignment() {
    let arena = Arena::new();
    let mut items = Vec::new();
    for i in 0..(LARGE_ALLOC_THRESHOLD / 8) {
        items.push(i as u64 + 1);
    }
    let slice = arena.alloc_slice(&items);
    assert_eq!(slice.as_ptr() as usize % std::mem::align_of::<u64>(), 0);
    assert_eq!(slice.len(), items.len());
    assert_eq!(slice[0], 1);
    assert_eq!(slice[slice.len() - 1], items.len() as u64);
}

#[test]
fn values_survive_many_chunk_boundaries() {
    let arena = Arena::new();
    let mut refs = Vec::new();
    for i in 0..50_000u64 {
        refs.push(arena.alloc(i.wrapping_mul(2_654_435_761)));
    }
    assert!(arena.chunk_count() >= 4);
    for (index, reference) in refs.iter().enumerate() {
        assert_eq!(**reference, (index as u64).wrapping_mul(2_654_435_761));
    }
}

#[test]
fn strings_slices_and_iterators_round_trip() {
    let arena = Arena::new();
    let s = arena.alloc_str("hello arena");
    assert_eq!(s, "hello arena");

    let slice = arena.alloc_slice(&[1u32, 2, 3, 4]);
    assert_eq!(slice, &[1, 2, 3, 4]);

    let collected = arena.alloc_iter(0..5u8);
    assert_eq!(collected, &[0, 1, 2, 3, 4]);

    assert_eq!(arena.alloc_str(""), "");
    assert_eq!(arena.alloc_slice::<u32>(&[]), &[] as &[u32]);
}

#[test]
fn allocated_bytes_and_capacity_are_tracked() {
    let arena = Arena::new();
    assert_eq!(arena.allocated_bytes(), 0);
    assert_eq!(arena.capacity(), 0);

    arena.alloc(0u64);
    arena.alloc(0u64);
    assert_eq!(arena.allocated_bytes(), 16);
    assert!(arena.capacity() >= DEFAULT_CHUNK_SIZE);
}

#[test]
fn with_capacity_preallocates_a_chunk() {
    let arena = Arena::with_capacity(64 * 1024);
    assert_eq!(arena.chunk_count(), 1);
    assert!(arena.capacity() >= 64 * 1024);
    let value = arena.alloc(1234u32);
    assert_eq!(*value, 1234);
    assert_eq!(arena.chunk_count(), 1, "the preallocated chunk is reused");
}

#[test]
fn reset_frees_chunks_and_restarts() {
    let mut arena = Arena::new();
    for i in 0..5_000u32 {
        arena.alloc(i);
    }
    assert!(arena.chunk_count() >= 2);
    let capacity_before = arena.capacity();
    assert!(capacity_before > 0);

    arena.reset();
    assert_eq!(arena.chunk_count(), 0);
    assert_eq!(arena.capacity(), 0);
    assert_eq!(arena.allocated_bytes(), 0);

    let value = arena.alloc(9u8);
    assert_eq!(*value, 9);
    assert_eq!(arena.chunk_count(), 1);
}

#[test]
fn dropping_the_arena_does_not_panic_under_load() {
    for _ in 0..64 {
        let arena = Arena::new();
        let mut refs = Vec::new();
        for i in 0..4_000u32 {
            refs.push(arena.alloc(i));
        }
        assert_eq!(refs.len(), 4_000);
        assert!(arena.chunk_count() >= 1);
    }
}

#[test]
fn chunk_alignment_constant_covers_u128() {
    assert_eq!(CHUNK_ALIGN % std::mem::align_of::<u128>(), 0);
}

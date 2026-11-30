use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use boxcar::Buckets;
use boxcar::buckets::{Index, MaybeZeroable, buckets_for_index_bits};
use thread_local::ThreadLocal;

const BUCKETS: usize = buckets_for_index_bits(usize::BITS);
const CHUNK: u32 = 256;

pub(super) struct Arena<T> {
    slots: Buckets<Slot<T>, BUCKETS>,
    next_chunk: ChunkCursor,
    cursors: ThreadLocal<Cursor>,
}

#[derive(Default)]
#[repr(align(64))]
struct ChunkCursor(AtomicU32);

#[derive(Default)]
#[repr(align(64))]
struct Cursor {
    next: AtomicU32,
    published: AtomicU32,
}

struct Slot<T> {
    active: AtomicBool,
    value: UnsafeCell<MaybeUninit<T>>,
}

impl<T> Default for Slot<T> {
    fn default() -> Slot<T> {
        Slot { active: AtomicBool::new(false), value: UnsafeCell::new(MaybeUninit::uninit()) }
    }
}

unsafe impl<T> MaybeZeroable for Slot<T> {
    fn zeroable() -> bool {
        true
    }
}

unsafe impl<T: Send + Sync> Sync for Slot<T> {}

impl<T> Slot<T> {
    #[inline]
    fn get(&self) -> Option<&T> {
        self.active
            .load(Ordering::Acquire)
            .then(|| unsafe { (*self.value.get()).assume_init_ref() })
    }
}

impl<T> Drop for Slot<T> {
    fn drop(&mut self) {
        if *self.active.get_mut() {
            unsafe { self.value.get_mut().assume_init_drop() };
        }
    }
}

impl<T> Arena<T> {
    pub(super) fn new() -> Arena<T> {
        Arena {
            slots: Buckets::new(),
            next_chunk: ChunkCursor::default(),
            cursors: ThreadLocal::new(),
        }
    }

    #[cold]
    fn reserve(&self) -> u32 {
        self.next_chunk
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                (next != u32::MAX).then_some(next.saturating_add(CHUNK))
            })
            .expect("interner capacity overflow")
    }

    #[inline]
    pub(super) fn push(&self, value: T) -> NonZeroU32 {
        let cursor = self.cursors.get_or_default();
        let mut index = cursor.next.load(Ordering::Relaxed);
        if index % CHUNK == 0 {
            index = self.reserve();
        }
        let id = NonZeroU32::new(index.wrapping_add(1)).expect("interner capacity overflow");
        cursor.next.store(id.get(), Ordering::Relaxed);
        let index = index as usize;
        let slot = self.slots.get_or_alloc(Index::new(index).expect("interner capacity overflow"));
        unsafe { (*slot.value.get()).write(value) };
        slot.active.store(true, Ordering::Release);
        let count = cursor.published.load(Ordering::Relaxed);
        cursor.published.store(count + 1, Ordering::Release);
        id
    }

    #[inline]
    pub(super) fn get(&self, index: usize) -> Option<&T> {
        self.slots.get(Index::new(index)?)?.get()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|(_, slot)| slot.get())
    }

    pub(super) fn count(&self) -> usize {
        self.cursors.iter().map(|cursor| cursor.published.load(Ordering::Acquire) as usize).sum()
    }
}

use std::cell::{RefCell, UnsafeCell};
use std::mem::MaybeUninit;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use once_cell::race::OnceBox;
use thread_local::ThreadLocal;

const WIDTH: usize = 1 << 16;
const PUBLISHED: u32 = 1 << u16::BITS;

struct Page<T> {
    slots: Box<[Slot<T>]>,
}

struct Slot<T> {
    value: UnsafeCell<MaybeUninit<T>>,
    flags: AtomicU32,
}

unsafe impl<T: Send + Sync> Sync for Page<T> {}

impl<T> Drop for Slot<T> {
    fn drop(&mut self) {
        if *self.flags.get_mut() != 0 {
            unsafe { self.value.get_mut().assume_init_drop() };
        }
    }
}

struct Writer {
    base: u32,
    next: usize,
}

impl Writer {
    fn push<T>(&mut self, page: &Page<T>, value: T, flags: u16) -> NonZeroU32 {
        let slot = self.next;
        let id = NonZeroU32::new(self.base | slot as u32).unwrap();
        let slot = &page.slots[slot];
        unsafe { (*slot.value.get()).write(value) };
        slot.flags.store(PUBLISHED | u32::from(flags), Ordering::Release);
        self.next += 1;
        id
    }
}

pub(super) struct Pages<T: Send + Sync> {
    pages: Box<[OnceBox<Page<T>>; WIDTH]>,
    next: AtomicUsize,
    writers: ThreadLocal<RefCell<Option<Writer>>>,
}

impl<T: Send + Sync> Pages<T> {
    pub(super) fn new() -> Pages<T> {
        let pages: Box<[_]> = (0..WIDTH).map(|_| OnceBox::new()).collect();
        Pages {
            pages: pages.try_into().ok().unwrap(),
            next: AtomicUsize::new(1),
            writers: ThreadLocal::new(),
        }
    }

    #[cold]
    fn writer(&self, capacity: usize) -> Writer {
        let index = self.next.fetch_add(1, Ordering::Relaxed);
        assert!(index < WIDTH, "interner capacity overflow");
        let slots = (0..capacity).map(|_| Slot {
            value: UnsafeCell::new(MaybeUninit::uninit()),
            flags: AtomicU32::new(0),
        });
        let page = Box::new(Page { slots: slots.collect() });
        assert!(self.pages[index].set(page).is_ok());
        Writer { base: (index as u32) << 16, next: 0 }
    }

    pub(super) fn push(&self, value: T, flags: u16) -> NonZeroU32 {
        let mut slot = self.writers.get_or_default().borrow_mut();
        let writer = slot.get_or_insert_with(|| self.writer(32));
        let mut page = self.pages[(writer.base >> 16) as usize].get().unwrap();
        if writer.next == page.slots.len() {
            *writer = self.writer((writer.next * 2).min(WIDTH));
            page = self.pages[(writer.base >> 16) as usize].get().unwrap();
        }
        writer.push(page, value, flags)
    }

    #[inline]
    fn slot(&self, id: NonZeroU32) -> &Slot<T> {
        let index = id.get();
        let page = self.pages[(index >> 16) as usize].get().unwrap();
        &page.slots[index as u16 as usize]
    }

    #[inline]
    pub(super) fn get(&self, id: NonZeroU32) -> &T {
        let slot = self.slot(id);
        assert_ne!(slot.flags.load(Ordering::Acquire), 0);
        unsafe { (&*slot.value.get()).assume_init_ref() }
    }

    #[inline]
    pub(super) fn flags(&self, id: NonZeroU32) -> u16 {
        self.slot(id).flags.load(Ordering::Relaxed) as u16
    }

    pub(super) fn metadata_values(&self) -> impl Iterator<Item = u16> + '_ {
        self.pages.iter().filter_map(OnceBox::get).flat_map(|page| {
            page.slots.iter().map_while(|slot| {
                let flags = slot.flags.load(Ordering::Acquire);
                (flags != 0).then_some(flags as u16)
            })
        })
    }
}

use std::cell::{RefCell, UnsafeCell};
use std::mem::MaybeUninit;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use thread_local::ThreadLocal;

const WIDTH: usize = 1 << 16;

struct Page<T> {
    values: Box<[UnsafeCell<MaybeUninit<T>>]>,
    flags: Box<[AtomicU16]>,
    published: AtomicUsize,
}

unsafe impl<T: Send + Sync> Sync for Page<T> {}

impl<T> Drop for Page<T> {
    fn drop(&mut self) {
        for value in &mut self.values[..*self.published.get_mut()] {
            unsafe { value.get_mut().assume_init_drop() };
        }
    }
}

struct Writer<T> {
    page: Arc<Page<T>>,
    base: u32,
    next: usize,
}

impl<T> Writer<T> {
    fn push(&mut self, value: T, flags: u16) -> NonZeroU32 {
        let slot = self.next;
        let id = NonZeroU32::new(self.base | slot as u32).unwrap();
        self.page.flags[slot].store(flags, Ordering::Relaxed);
        unsafe { (*self.page.values[slot].get()).write(value) };
        self.next += 1;
        self.page.published.store(self.next, Ordering::Release);
        id
    }
}

pub(super) struct Pages<T: Send + Sync> {
    pages: Box<[OnceLock<Arc<Page<T>>>; WIDTH]>,
    next: AtomicUsize,
    writers: ThreadLocal<RefCell<Option<Writer<T>>>>,
}

impl<T: Send + Sync> Pages<T> {
    pub(super) fn new() -> Pages<T> {
        let pages: Box<[_]> = (0..WIDTH).map(|_| OnceLock::new()).collect();
        Pages {
            pages: pages.try_into().ok().unwrap(),
            next: AtomicUsize::new(1),
            writers: ThreadLocal::new(),
        }
    }

    #[cold]
    fn writer(&self, capacity: usize) -> Writer<T> {
        let index = self.next.fetch_add(1, Ordering::Relaxed);
        assert!(index < WIDTH, "interner capacity overflow");
        let page = Arc::new(Page {
            values: (0..capacity).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect(),
            flags: (0..capacity).map(|_| AtomicU16::new(0)).collect(),
            published: AtomicUsize::new(0),
        });
        assert!(self.pages[index].set(Arc::clone(&page)).is_ok());
        Writer { page, base: (index as u32) << 16, next: 0 }
    }

    pub(super) fn push(&self, value: T, flags: u16) -> NonZeroU32 {
        let mut slot = self.writers.get_or_default().borrow_mut();
        let writer = slot.get_or_insert_with(|| self.writer(32));
        if writer.next == writer.page.values.len() {
            *writer = self.writer((writer.next * 2).min(WIDTH));
        }
        writer.push(value, flags)
    }

    #[inline]
    pub(super) fn get(&self, id: NonZeroU32) -> &T {
        let index = id.get();
        let page = self.pages[(index >> 16) as usize].get().unwrap();
        let slot = index as u16 as usize;
        assert!(slot < page.published.load(Ordering::Acquire));
        unsafe { (&*page.values[slot].get()).assume_init_ref() }
    }

    #[inline]
    pub(super) fn flags(&self, id: NonZeroU32) -> u16 {
        let index = id.get();
        self.pages[(index >> 16) as usize].get().unwrap().flags[index as u16 as usize]
            .load(Ordering::Relaxed)
    }

    pub(super) fn metadata_values(&self) -> impl Iterator<Item = u16> + '_ {
        self.pages.iter().filter_map(OnceLock::get).flat_map(|page| {
            page.flags[..page.published.load(Ordering::Acquire)]
                .iter()
                .map(|flag| flag.load(Ordering::Relaxed))
        })
    }
}

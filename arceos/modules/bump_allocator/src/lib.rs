#![no_std]


use core::num;

use allocator::{BaseAllocator, ByteAllocator, PageAllocator};

/// Early memory allocator
/// Use it before formal bytes-allocator and pages-allocator can work!
/// This is a double-end memory range:
/// - Alloc bytes forward
/// - Alloc pages backward
///
/// [ bytes-used | avail-area | pages-used ]
/// |            | -->    <-- |            |
/// start       b_pos        p_pos       end
///
/// For bytes area, 'count' records number of allocations.
/// When it goes down to ZERO, free bytes-used area.
/// For pages area, it will never be freed!
///
pub struct EarlyAllocator<const SIZE: usize> {
    start: usize,
    end: usize,
    b_pos: usize,
    p_pos: usize,
    count: usize,
}

impl<const SIZE: usize> EarlyAllocator<SIZE> {
    pub const fn new() -> Self {
        Self {
            start:0,
            end:0,
            b_pos:0,
            p_pos:0,
            count:0
        }
    }

    fn full_pages_in_range(start:usize,end:usize) -> usize{
    if !SIZE.is_power_of_two(){
        return 0;
    }

    let first_patge = start.div_ceil(SIZE);
    let end_page = end /SIZE;

    end_page.saturating_sub(first_patge)
    }
}

impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        
        let end = start.checked_add(size).expect("allocator regin overflow");

        self.start = start;
        self.end = end;
        self.b_pos = start;
        self.p_pos = end;
        self.count = 0;
    }

    fn add_memory(&mut self, start: usize, size: usize) -> allocator::AllocResult {
        todo!()
    }
}



impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
    fn alloc(
        &mut self,
        layout: core::alloc::Layout,
    ) -> allocator::AllocResult<core::ptr::NonNull<u8>> {

        if layout.size() == 0{
            return Err(allocator::AllocError::InvalidParam);
        }

        let align_mask = layout.align() -1;

        let addr = self.b_pos.checked_add(align_mask).ok_or(allocator::AllocError::NoMemory)?
        & !align_mask;

        let end = addr.checked_add(layout.size()).ok_or(allocator::AllocError::NoMemory)?;

        if end > self.p_pos{
            return Err(allocator::AllocError::NoMemory);
        }

        let ptr = core::ptr::NonNull::new(addr as *mut u8).ok_or(allocator::AllocError::InvalidParam)?;

        self.b_pos = end;
        
        self.count +=1 ;
        
        Ok(ptr)
    }

    fn dealloc(&mut self, pos: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        self.count = self.count.checked_sub(1).expect("dealloc without a live allocation");

        if self.count == 0{
            self.b_pos = self.start;
        }
    }

    fn total_bytes(&self) -> usize {
        self.end -self.start
    }

    fn used_bytes(&self) -> usize {
        self.b_pos - self.start
    }

    fn available_bytes(&self) -> usize {
        self.p_pos - self.b_pos
    }


}

impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
    const PAGE_SIZE: usize = SIZE;

    fn alloc_pages(
        &mut self,
        num_pages: usize,
        align_pow2: usize,
    ) -> allocator::AllocResult<usize> {
        use allocator::AllocError;

        if num_pages == 0 || !SIZE.is_power_of_two() || !align_pow2.is_power_of_two() || align_pow2 < SIZE{
            return Err(AllocError::InvalidParam);
        }
    
        let bytes = num_pages.checked_mul(SIZE).ok_or(AllocError::NoMemory)?;

        let candidate = self.p_pos.checked_sub(bytes).ok_or(AllocError::NoMemory)?;

        let addr = candidate & !(align_pow2 -1);

        if addr < self.b_pos{
            return Err(AllocError::NoMemory);
        }

        self.p_pos = addr;

        Ok(addr)
    }


    fn dealloc_pages(&mut self, _pos: usize, _num_pages: usize) {
        //
    }

    fn total_pages(&self) -> usize {
        Self::full_pages_in_range(self.start, self.end)
    }

    fn used_pages(&self) -> usize {
        Self::full_pages_in_range(self.p_pos, self.end)
    }

    fn available_pages(&self) -> usize {
        Self::full_pages_in_range(self.b_pos, self.p_pos)
    }
}
//! Alocador de teste que denuncia qualquer alocação no caminho do áudio.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

thread_local! {
    static OPERATIONS: Cell<usize> = const { Cell::new(0) };
}

struct CountingAllocator;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn count() {
    // Falha só no encerramento da linha, quando ninguém mais está medindo.
    let _ = OPERATIONS.try_with(|operations| operations.set(operations.get() + 1));
}

// SAFETY: só conta e repassa tudo ao alocador do sistema, com os mesmos argumentos.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        // SAFETY: mesmo contrato recebido de quem chamou.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        count();
        // SAFETY: `pointer` veio de `System.alloc` com este `layout`.
        unsafe { System.dealloc(pointer, layout) }
    }
}

pub fn assert_no_allocation(action: impl FnOnce()) {
    let before = OPERATIONS.get();
    action();
    assert_eq!(OPERATIONS.get() - before, 0, "o caminho do áudio mexeu na memória");
}

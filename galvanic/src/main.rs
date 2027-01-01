#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(galvanic::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;
use bootloader::{BootInfo, entry_point};
use core::panic::PanicInfo;
use galvanic::println;
use galvanic::task::{Task, executor::Executor, keyboard};

entry_point!(kernel_main);

/// The main entry point for the kernel
fn kernel_main(boot_info: &'static BootInfo) -> ! {
    use galvanic::{
        allocator,
        memory::{self, BootInfoFrameAllocator},
    };
    use x86_64::VirtAddr;
    println!("GALVANIC\nAn experimental Unikernel for HFT simulation using x86_64 architecture\n");
    galvanic::init();
    // Initialize memory management
    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(phys_mem_offset) };
    let mut frame_allocator = unsafe { BootInfoFrameAllocator::init(&boot_info.memory_map) };
    // Initialize the heap allocator
    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap initialization failed");
    #[cfg(test)]
    test_main();

    let mut executor = Executor::new();
    executor.spawn(Task::new(keyboard::print_keypresses()));
    executor.run();
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    galvanic::hlt_loop();
}

/// This function is called on panic in test mode.
#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    galvanic::test_panic_handler(info)
}

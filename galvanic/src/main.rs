#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(galvanic::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use galvanic::println;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Galvanic{}", "!");
    galvanic::init();

    let ptr = 0x205544 as *mut u8;
    unsafe {
        let _x = *ptr;
    }
    println!("read worked");

    use x86_64::registers::control::Cr3;
    let (level_4_page_table, _) = Cr3::read();
    println!(
        "Level 4 page table at: {:?}",
        level_4_page_table.start_address()
    );

    unsafe {
        *ptr = 42;
    }
    println!("write worked");

    #[cfg(test)]
    test_main();

    println!("It won't crash");
    galvanic::hlt_loop();
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    galvanic::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    galvanic::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1, 1);
}

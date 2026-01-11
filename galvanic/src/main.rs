#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(galvanic::test_runner)]
#![reexport_test_harness_main = "test_main"]

use galvanic::println;
use core::panic::PanicInfo;


#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Galvanic{}", "!");
    
    galvanic::init();
    x86_64::instructions::interrupts::int3();

    unsafe {
        *(0xdeadbeef as *mut u8) = 42;
    };
    
    #[cfg(test)]
    test_main();
    
    println!("It won't crash");

    loop {}
}

/// This function is called on panic.
#[cfg(not(test))] 
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    galvanic::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(0, 1);
}
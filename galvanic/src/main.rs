#![no_std]
#![no_main]

mod vga_buffer;
use core::panic::PanicInfo;

///static HELLO: &[u8] = b":'######::::::'###::::'##:::::::'##::::'##::::'###::::'##::: ##:'####::'######::\n'##... ##::::'## ##::: ##::::::: ##:::: ##:::'## ##::: ###:: ##:. ##::'##... ##:\n ##:::..::::'##:. ##:: ##::::::: ##:::: ##::'##:. ##:: ####: ##:: ##:: ##:::..::\n ##::'####:'##:::. ##: ##::::::: ##:::: ##:'##:::. ##: ## ## ##:: ##:: ##:::::::\n ##::: ##:: #########: ##:::::::. ##:: ##:: #########: ##. ####:: ##:: ##:::::::\n ##::: ##:: ##.... ##: ##::::::::. ## ##::: ##.... ##: ##:. ###:: ##:: ##::: ##:\n. ######::: ##:::: ##: ########:::. ###:::: ##:::: ##: ##::. ##:'####:. ######::\n:......::::..:::::..::........:::::...:::::..:::::..::..::::..::....:::......:::\n";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello, this is 1Galvanic{}", "!");
    println!("Hello, this is 2Galvanic{}", "!");
    println!("Hello, this is 3Galvanic{}", "!");
    println!("Hello, this is 4Galvanic{}", "!");
    println!("Hello, this is 5Galvanic{}", "!");
    println!("Hello, this is 6Galvanic{}", "!");
    println!("Hello, this is 7Galvanic{}", "!");
    println!("Hello, this is 8Galvanic{}", "!");
    println!("Hello, this is 9Galvanic{}", "!");
    println!("Hello, this is 10Galvanic{}", "!");
    println!("Hello, this is 11Galvanic{}", "!");
    println!("Hello, this is 12Galvanic{}", "!");
    loop {}
}

/// This function is called on panic.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

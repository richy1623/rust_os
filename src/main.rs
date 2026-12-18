#![no_std]
#![no_main]

#[cfg(not(test))]
use core::panic::PanicInfo;
#[cfg(not(test))]
use rust_os::*;

#[cfg(not(test))]
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("========================================");
    println!("          rust_os v0.1.0 (x86_64)       ");
    println!("========================================");
    rust_os::init(LogLevel::Verbose);
    println!();
    println!("System ready. Type on your keyboard:");
    print!("> ");
    hlt_loop();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    print!("\n{}", info);
    hlt_loop();
}

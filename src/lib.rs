#![no_std]
#![cfg_attr(test, no_main)]
#![feature(custom_test_frameworks)]
#![feature(abi_x86_interrupt)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

pub mod gdt;
pub mod interupt;
pub mod memory;
pub mod qemu_exit;
pub mod serial;
pub mod vga_buffer;

pub fn init() {
    gdt::init();
    interupt::init();
    unsafe {
        interupt::pic::PROGRAMMABLE_INTERRUPT_CONTROLLER
            .lock()
            .initialize()
    };
    x86_64::instructions::interrupts::enable();
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}

use core::ops::Fn;
use core::panic::PanicInfo;

#[cfg(test)]
use bootloader::BootInfo;
#[cfg(test)]
use bootloader::entry_point;

pub trait Testable {
    fn run(&self) -> ();
}

impl<T> Testable for T
where
    T: Fn(),
{
    fn run(&self) {
        serial_println!("{}...\t", core::any::type_name::<T>());
        self();
        serial_println!("[ok]");
    }
}

pub fn test_runner(tests: &[&dyn Testable]) {
    serial_println!("Running {} tests", tests.len());
    for test in tests {
        test.run();
    }
    qemu_exit::exit_qemu(qemu_exit::QemuExitCode::Success);
}

pub fn test_panic_handler(info: &PanicInfo) -> ! {
    serial_println!("[failed]\n");
    serial_println!("Error: {}\n", info);
    qemu_exit::exit_qemu(qemu_exit::QemuExitCode::Failed);
    hlt_loop();
}

#[cfg(test)]
entry_point!(test_main_entry);

#[cfg(test)]
pub fn test_main_entry(_boot_info: &'static BootInfo) -> ! {
    init();
    test_main();

    hlt_loop();
}

#[cfg(test)]
#[panic_handler]
pub fn panic(info: &PanicInfo) -> ! {
    test_panic_handler(info)
}

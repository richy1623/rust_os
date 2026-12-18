#![no_std]
#![no_main]

#[cfg(not(test))]
use bootloader::BootInfo;
use bootloader::entry_point;
#[cfg(not(test))]
use core::panic::PanicInfo;
#[cfg(not(test))]
use rust_os::*;
use x86_64::structures::paging::{OffsetPageTable, Translate};

#[cfg(not(test))]
entry_point!(main);

#[cfg(not(test))]
pub fn main(boot_info: &'static BootInfo) -> ! {
    use x86_64::VirtAddr;

    rust_os::init();

    let phys_mem_offset = VirtAddr::new(boot_info.physical_memory_offset);

    let addresses = [
        // the identity-mapped vga buffer page
        0xb8000,
        // some code page
        0x201008,
        // some stack page
        0x0100_0020_1a10,
        // virtual address mapped to physical address 0
        boot_info.physical_memory_offset,
    ];
    // new: initialize a mapper
    let mapper: OffsetPageTable<'static> = unsafe { memory::init(phys_mem_offset) };

    for &address in &addresses {
        let virt = VirtAddr::new(address);
        // new: use the `mapper.translate_addr` method
        let phys = mapper.translate_addr(virt);
        println!("{:?} -> {:?}", virt, phys);
    }
    hlt_loop()
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    print!("\n{}", info);
    hlt_loop();
}

# rust_os

A bare-metal **x86_64 operating system kernel** written in freestanding Rust (`#![no_std]`, `#![no_main]`). Built from scratch with a custom target specification, VGA text-mode driver, GDT/TSS with Interrupt Stack Table (IST), IDT CPU exception handlers, chained 8259 PIC hardware interrupts (timer & PS/2 keyboard), UART 16550 serial I/O, and an automated headless QEMU test harness.

---

## Screenshots

### Kernel Boot Sequence
Booting the kernel image in QEMU initializes the memory-mapped VGA text buffer, GDT/TSS, IDT exception handlers, and 8259 PIC hardware interrupts:

![Kernel Boot Screen](docs/images/boot.png)

### Interactive PS/2 Keyboard Input (IRQ 1)
Hardware keyboard interrupts are routed through the chained 8259 PIC, decoded from PS/2 Scancode Set 1, and rendered directly to the VGA text buffer:

![PS/2 Keyboard Input](docs/images/keyboard_input.png)

### Page Fault Exception Diagnostics
Triggering a write to an unmapped address (`0xdeadbeef`) invokes the IDT page fault handler, reporting the faulting virtual address from `CR2`, the error code, and the full CPU `InterruptStackFrame`:

![Page Fault Handler](docs/images/page_fault.png)

---

## Key Features

- **Freestanding x86_64 Kernel (`#![no_std]`, `#![no_main]`)**: Compiles against a custom target specification (`x86_64-rust_os.json`) with soft-float ABI, disabled red zone, `rust-lld` linking, and `build-std` (`core`, `compiler_builtins`).
- **VGA Text-Mode Driver (`src/vga_buffer.rs`)**: Direct memory-mapped I/O at `0xb8000` (80×25) using `core::ptr::write_volatile` / `read_volatile`, automatic line wrapping and scrolling, and deadlock-free `print!` / `println!` macros protected by `spin::Mutex` with interrupts disabled during critical sections.
- **GDT & TSS with Double-Fault IST (`src/gdt.rs`)**: Configures a Global Descriptor Table and Task State Segment with a dedicated 20 KiB Interrupt Stack Table (IST) stack so kernel stack overflows are caught cleanly instead of causing a triple fault.
- **CPU Exception Handling (`src/interupt.rs`)**: Interrupt Descriptor Table (IDT) handlers for:
  - Breakpoint (`int3`)
  - Double Fault (running on the dedicated IST stack)
  - Page Fault (inspects `CR2`, `PageFaultErrorCode`, and `InterruptStackFrame`)
- **Hardware Interrupts via 8259 PIC (`src/interupt/pic.rs`)**: Remaps the chained 8259 Programmable Interrupt Controllers to offsets `32` and `40`, handling PIT Timer (IRQ 0) and PS/2 Keyboard (IRQ 1, port `0x60`) interrupts with `pc-keyboard` scancode decoding.
- **Power-Efficient Idle Loop**: Uses the x86_64 `hlt` instruction (`hlt_loop`) to halt the CPU until the next interrupt arrives.
- **Serial I/O & Automated QEMU Test Framework (`src/serial.rs`, `src/qemu_exit.rs`)**: Uses a UART 16550 serial port (`0x3F8`) and QEMU's `isa-debug-exit` device (`0xf4`) with Rust's `custom_test_frameworks` to run unit and integration tests headlessly.

---

## Project Structure

```text
rust_os/
├── .cargo/config.toml            # Custom target, build-std, and bootimage runner config
├── x86_64-rust_os.json           # Bare-metal x86_64 target specification
├── rust-toolchain.toml           # Nightly Rust toolchain configuration
├── src/
│   ├── main.rs                   # Kernel entry point (_start) and panic handler
│   ├── lib.rs                    # Subsystem initialization and custom test runner
│   ├── vga_buffer.rs             # Memory-mapped VGA text-mode driver & print! macros
│   ├── gdt.rs                    # Global Descriptor Table & Task State Segment (IST)
│   ├── interupt.rs               # Interrupt Descriptor Table & CPU exception handlers
│   ├── interupt/pic.rs           # 8259 PIC setup, timer IRQ, and PS/2 keyboard driver
│   ├── serial.rs                 # UART 16550 serial port driver for test output
│   └── qemu_exit.rs              # QEMU isa-debug-exit helper for automated tests
└── tests/
    ├── basic_boot.rs             # Integration test verifying boot & VGA println!
    ├── common/mod.rs             # Custom test harness macros (should_panic / should_run)
    └── interupt/
        ├── page_fault.rs         # Integration test triggering a page fault (0xdeadbeef)
        └── stack_overflow.rs     # Integration test verifying IST double-fault handling
```

---

## Getting Started

### Prerequisites

1. **Rust Nightly** with `rust-src` and `llvm-tools-preview`:
   ```bash
   rustup toolchain install nightly
   rustup component add rust-src llvm-tools-preview --toolchain nightly
   ```
2. **`bootimage`** (0.10.5+):
   ```bash
   cargo install bootimage
   ```
3. **QEMU** (`qemu-system-x86_64` available on your `PATH`):
   - **Windows**: `winget install SoftwareFreedomConservancy.QEMU`
   - **macOS**: `brew install qemu`
   - **Linux (Debian/Ubuntu)**: `sudo apt install qemu-system-x86`

### Build & Run in QEMU

```bash
cargo run
```

This compiles the kernel, builds the bootable disk image via `bootimage`, and launches it in QEMU. Once booted, you can type directly into the QEMU window to test the PS/2 keyboard interrupt handler.

To build the bootable image without launching QEMU:

```bash
cargo bootimage
```

### Run the Test Suite

All unit and integration tests boot inside headless QEMU instances and report results over the serial port:

```bash
cargo test
```

Expected output:

```text
Running 4 tests
rust_os::interupt::tests::test_breakpoint_handler...   [ok]
rust_os::vga_buffer::test::test_vga_write...           [ok]
rust_os::vga_buffer::test::test_vga_write_long_line... [ok]
rust_os::vga_buffer::test::test_vga_write_new_line...  [ok]

Running 1 tests
basic_boot::test_println...                            [ok]

page_fault::page_fault...                              [ok]

stack_overflow::stack_overflow...                      [ok]
```

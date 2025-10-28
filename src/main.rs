#![no_std]
#![no_main]

use core::panic::PanicInfo;
use syscalls::{syscall3, Sysno};

mod shims;

const STDIN: usize = 0;
const STDOUT: usize = 1;

#[unsafe(no_mangle)]
#[unsafe(naked)]
pub extern "C" fn _start() -> ! {
    // Kernel enters with RSP = 16n
    core::arch::naked_asm!(
        "call {rust_main}", // Call rust_main so at RSP is `16n - 8` when rust_main starts
        //"sub rsp, 8",
        //jmp {rust_main}
        rust_main = sym rust_main,
    );
}

//extern "C" fn rust_main() -> ! {
fn rust_main() -> ! {
    let mut buf = [0u8; 128];

    loop {
        // read from stdin
        let n = unsafe {
            syscall3(Sysno::read, STDIN, buf.as_mut_ptr() as usize, buf.len())
                .unwrap_or(0)
        };

        if n == 0 {
            // EOF -> exit
            exit(0);
        }

        // echo to stdout
        unsafe {
            syscall3(Sysno::write, STDOUT, buf.as_ptr() as usize, n).ok();
        }
    }
}

fn exit(code: usize) -> ! {
    unsafe {
        syscalls::syscall1(Sysno::exit, code).ok();
    }
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    exit(1);
}

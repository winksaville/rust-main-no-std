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
        "mov  rbx, rsp",            // save original RSP (points to argc)
        "mov  rdi, [rbx]",          // rdi = argc (u64)
        "lea  rsi, [rbx+8]",        // rsi = &argv[0]
        "lea  rdx, [rsi + rdi*8 + 8]", // rdx = &envp[0] = &argv[argc] + 1 (skip NULL)
        "call {rust_main}",         // callee entry sees RSP % 16 == 8
        "ud2",
        rust_main = sym rust_main,
    );
}

fn rust_main(argc: usize,
             _argv: *const *const u8,
             _envp: *const *const u8) -> ! {
    let mut buf = [0u8; 128];
    let s = "argc=";
    let n = s.len();

    _ = unsafe { syscall3(Sysno::write, STDOUT, s.as_ptr() as usize, n).ok(); };
    buf[0] = argc as u8 + 0x30;
    buf[1] = b'\n';
    _ = unsafe { syscall3(Sysno::write, STDOUT, buf.as_mut_ptr() as usize, 2).ok(); };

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

#[cfg(not(test))] // Avoid vscode rust-analyzer error
                  //   error[E0152]: found duplicate lang item `panic_impl`
                  // https://chatgpt.com/share/6900e60b-4ecc-800c-80d0-7850fb68691d
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    exit(1);
}

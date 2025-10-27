#![allow(non_snake_case)]

#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dst: *mut u8, val: i32, n: usize) -> *mut u8 {
    let mut p = dst;
    let b = val as u8;
    for _ in 0..n {
        unsafe { core::ptr::write(p, b); }
        unsafe { p = p.add(1); }
    }
    dst
}


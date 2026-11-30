//@ needs-asm-support
#![deny(unsafe_code)]

use std::arch::global_asm;

#[allow(unsafe_code)]
mod allowed_unsafe {
    unsafe std::arch::global_asm!("");
}

macro_rules! unsafe_in_macro {
    () => {
        unsafe global_asm!(""); //~ ERROR: usage of `core::arch::global_asm`
    };
}

unsafe global_asm!(""); //~ ERROR: usage of `core::arch::global_asm`
unsafe_in_macro!();

fn main() {}

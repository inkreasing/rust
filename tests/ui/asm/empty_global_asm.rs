//@ needs-asm-support
//@ run-pass

use std::arch::global_asm;

global_asm!(""); //~ WARN: global_asm will require unsafe in a future edition

fn main() {}

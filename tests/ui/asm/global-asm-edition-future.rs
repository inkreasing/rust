//@ compile-flags: -Zunstable-options
//@ edition: future

use std::arch::global_asm;

global_asm!(""); //~ ERROR: global_asm requires unsafe
unsafe global_asm!("");

fn main() {}

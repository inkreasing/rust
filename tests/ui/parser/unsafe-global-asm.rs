use std::arch::global_asm;

unsafe global_asm!("");
global_asm!(""); //~ WARN: global_asm will require unsafe in a future edition
safe global_asm!(""); //~ ERROR: expected one of `!` or `::`, found `global_asm`

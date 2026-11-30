use std::arch::global_asm;

unsafe global_asm!("");
global_asm!("");
safe global_asm!(""); //~ ERROR: expected one of `!` or `::`, found `global_asm`

#![no_main]
#![no_std]

#[cortex_m_rt::entry]
fn main() -> ! {
    loop {}
}

use core::panic::PanicInfo;

#[panic_handler]
#[inline(never)]
fn panic(_panic: &PanicInfo<'_>) -> ! {
    loop {}
}

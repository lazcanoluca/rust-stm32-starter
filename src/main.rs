#![no_main]
#![no_std]

use defmt_rtt as _; // global logger
use panic_probe as _;

// use stm32f4xx_hal as _;

#[cortex_m_rt::entry]
fn main() -> ! {
    defmt::println!("Hello, world!");

    loop {}
}

#[defmt::panic_handler]
fn panic() -> ! {
    todo!()
}

#![no_std]
#![no_main]

use cortex_m::asm;
use cortex_m_rt::entry;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};
use stm32f3xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("Hello, world!");

    let peripherals = pac::Peripherals::take().unwrap();
    let mut reset_clock_control = peripherals.RCC.constrain();

    loop {
        rprintln!("Running. . .");
        asm::delay(5_400_000);
    }
}

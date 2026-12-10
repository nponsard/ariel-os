#![no_main]
#![no_std]

use ariel_os::{
    asynch::yield_now,
    debug::{ExitCode, exit},
    gpio::Output,
    hal,
    i2c::controller::{Kilohertz, highest_freq_in},
    log::{Debug2Format, error, info},
};

use embedded_hal_async::i2c::I2c;
use heapless::{String, Vec};

ariel_os::hal::define_peripherals!(ExpPeripherals {
    exp: P0_03,
    pin1: P0_18,
    pin2: P0_19
});

ariel_os::hal::group_peripherals!(Peripherals {
    i2c: ariel_os_boards::pins::I2c0,
    exp: ExpPeripherals,
});

#[ariel_os::task(autostart, peripherals)]
async fn i2c_scanner(peripherals: Peripherals) {
    let mut out = Output::new(peripherals.exp.exp, ariel_os::gpio::Level::High);
    // let mut p1 = Output::new(peripherals.exp.pin1, ariel_os::gpio::Level::High);
    // let mut p2 = Output::new(peripherals.exp.pin2, ariel_os::gpio::Level::High);

    out.set_high();
    // p1.set_low();
    // p2.set_low();

    let mut i2c_config = hal::i2c::controller::Config::default();
    i2c_config.frequency = const { highest_freq_in(Kilohertz::kHz(10)..=Kilohertz::kHz(400)) };

    let mut i2c_bus = peripherals.i2c.build_with_config(i2c_config);

    info!("Checking for I2C devices on the bus...");

    // for addr in 1..=255 {
    //     // The byte is unnecessary, but this otherwise always fails on RP.
    //     let mut buf = [0u8; 1];
    //     match i2c_bus.read(addr, &mut buf).await {
    //         Ok(_) => {
    //             info!("Found device at address 0x{:x}", addr);
    //         }
    //         Err(e) => {
    //             error!("Err(0x{:x}): {:?}", addr, Debug2Format(&e));
    //         }
    //     }
    // }
    info!("Done checking. Have a great day!");

    loop {
        // The byte is unnecessary, but this otherwise always fails on RP.
        let mut buf = [0u8; 128];
        if i2c_bus.write_read(0x42, &[0xFF], &mut buf).await.is_ok() {
            // info!("data 0x{:x}", buf[0]);
            let a: Vec<u8, 128> = buf.iter().filter(|d| **d != 0xff).cloned().collect();
            if a.len() >= 1 {
                info!("data: {}", str::from_utf8(&a).unwrap());
            }
        }
        // let v = heapless::Vec::from_array(buf);
    }

    info!("Done checking. Have a great day!");
    exit(ExitCode::SUCCESS);
}

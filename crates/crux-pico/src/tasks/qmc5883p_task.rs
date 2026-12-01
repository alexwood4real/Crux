/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * Crux
 *
 * FILE:
 * qmc5883_task.rs
 *
 * Description:
 * Task that reads and processes data from QMC 5883P
 **************************************************************/

/* Public Crates */
use embassy_time::Timer;
use log::{error, info};
use qmc5883p::Qmc5883PConfig;

/* Local Crates */
use crate::drivers::qmc5883p_driver::QMC5883PI2c;

#[embassy_executor::task]
pub async fn qmc5883p_task(mut qmc5883p: QMC5883PI2c, cfg: Qmc5883PConfig) -> ! {
    /* Task: Read QMC 5883P Data */
    loop {
        match qmc5883p.read_x_y_z().await {
            Ok([x, y, z]) => {
                let [x_ut, y_ut, z_ut] = convert_gauss_to_microtesla([x, y, z], cfg.rng.sensitivity());
                info!("fields (microTeslas): x ={} y={} z={}", x_ut, y_ut, z_ut)
            },
            Err(e) => error!("Failed to read QMC5883P fields: {:?}", e),
        }
        Timer::after_millis(100).await;
    }
}

fn convert_gauss_to_microtesla(f: [i16; 3], s: f32) -> [f32; 3] {
    let ut = f.map(|g| (g as f32 / s) * 100.0);
    ut
}
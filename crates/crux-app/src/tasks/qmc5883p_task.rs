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
use nav_core::magnetometer::FieldData;
use qmc5883p::Qmc5883PConfig;

/* Local Crates */
use crate::drivers::qmc5883p_driver::QMC5883PI2c;

#[embassy_executor::task]
pub async fn qmc5883p_task(mut qmc5883p: QMC5883PI2c, cfg: Qmc5883PConfig) -> ! {
    /* read data from a single sample */
    loop {
        let measurements = match qmc5883p.read_x_y_z().await {
            Ok(m) => {
                convert_gauss_to_microtesla(m, cfg.rng.sensitivity())
            },
            Err(e) => {
                error!("Failed to read QMC5883P data: {:?}", e);
                Timer::after_millis(100).await;
                continue;
            }
        };

        /* convert sample to readable data */
        let fields: FieldData = FieldData {
            fields: measurements,
        };

        /* compute magnetometer data from sensor data */
        if let Some(magno_data) = fields.calculate() {
            info!(
                "Fields (x,y,x): ({}, {}, {}) uT",
                magno_data.fields[0], magno_data.fields[1], magno_data.fields[2]
            );
            info!("Magnitude: {} uT", magno_data.magnitude);
            info!(
                "Horizontal Magnitude: {} uT",
                magno_data.horizontal_magnitude
            );
            info!("Inclination: {} rad", magno_data.inclination);
            info!("Magnetic Heading: {} rad", magno_data.magnetic_heading);
        } else {
            info!("Failed to read sample from QMC 5883P");
        }

        /* wait 100 ms before going again */
        Timer::after_millis(100).await;
    }
}

fn convert_gauss_to_microtesla(f: [i16;3], s: f32) -> [f32; 3] {
        let ut = f.map(|g| (g as f32 / s) * 100.0);
        ut
    }

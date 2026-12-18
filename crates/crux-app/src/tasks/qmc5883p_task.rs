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
use embassy_time::{Duration, Instant, Ticker};
use log::{error, info};
use nav_core::{
    magnetometer::{FieldData, MagnetometerData},
    math::conversions::convert_gauss_to_microtesla,
    measurement::{Measurement, Status},
    time::Timestamp,
};
use qmc5883p::Qmc5883PConfig;

/* Local Crates */
use crate::board::sensors::QMC_5883P_HZ;
use crate::drivers::qmc5883p_driver::QMC5883PI2c;

#[embassy_executor::task]
pub async fn qmc5883p_task(mut qmc5883p: QMC5883PI2c, cfg: Qmc5883PConfig) -> ! {
    /* create time keeping */
    let mut ticker = Ticker::every(Duration::from_hz(QMC_5883P_HZ));
    let mut seq: u32 = 0;

    /* QMC 5883P task */
    loop {
        /* update time before reading */
        ticker.next().await;
        seq = seq.wrapping_add(1);

        /* read magnetometer sample */
        let t = Timestamp(Instant::now().as_micros());
        let mag_m: Measurement<MagnetometerData> = match qmc5883p.read_x_y_z().await {
            Ok(m) => {
                /* convert sample to readable data */
                let mag: FieldData = FieldData {
                    fields: convert_gauss_to_microtesla(m, cfg.rng.sensitivity()),
                };

                /* measure sample */
                match mag.calculate() {
                    Some(d) => Measurement::valid(t, seq, d),
                    None => Measurement::invalid(t, seq, Status::OutOfRange),
                }
            }
            Err(e) => {
                error!("Failed to read QMC5883P data: {:?}", e);
                Measurement::invalid(t, seq, Status::SensorError)
            }
        };

        /* handle calculated data (#31) */
        if let Some(m) = mag_m.value {
            info!("Magnetometer OK, {}", m.magnitude);
        } else {
            info!("Magnetometer Not Read");
        }
    }
}

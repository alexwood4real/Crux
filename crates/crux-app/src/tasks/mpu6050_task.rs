/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * Crux
 *
 * FILE:
 * mpu6050_task.rs
 *
 * Description:
 * Task that reads and processes data from MPU 6050
 **************************************************************/

/* Public Crates */
use embassy_time::{Duration, Instant, Ticker};
use log::{error, info};
use nav_core::{
    accelerometer::{AccelData, AccelerometerData},
    gyroscope::{GyroData, GyroscopeData},
    math::conversions::{convert_dps_to_rps, convert_g_to_mps2},
    measurement::{Measurement, Status},
    time::Timestamp,
};

/* Local Crates */
use crate::board::{calibration::GYRO_CAL, sensors::MPU_6050_HZ};
use crate::drivers::mpu6050_driver::MPU6050I2c;

fn now() -> Timestamp {
    Timestamp(Instant::now().as_micros())
}

#[embassy_executor::task]
pub async fn mpu6050_task(mut mpu6050: MPU6050I2c) -> ! {
    /* create time keeping */
    let mut ticker = Ticker::every(Duration::from_hz(MPU_6050_HZ));
    let mut seq: u32 = 0;

    /* MPU 6050 task */
    loop {
        /* update time before reading */
        ticker.next().await;
        seq = seq.wrapping_add(1);

        /* read accelerometer sample */
        let t_a = now();
        let accel_m: Measurement<AccelerometerData> = match mpu6050.accel_g() {
            Ok(f) => {
                /* convert sample to readable data */
                let accel: AccelData = AccelData {
                    fields: convert_g_to_mps2(f),
                };

                /* measure sample */
                match accel.calculate() {
                    Some(d_a) => Measurement::valid(t_a, seq, d_a),
                    None => Measurement::invalid(t_a, seq, Status::OutOfRange),
                }
            }
            Err(e) => {
                error!("Failed to read acceleration fields: {:?}", e);
                Measurement::invalid(t_a, seq, Status::SensorError)
            }
        };

        /* read gyroscope sample */
        let t_g = now();
        let gyro_m: Measurement<GyroscopeData> = match mpu6050.gyro_dps() {
            Ok(f) => {
                /* convert sample to readable data */
                let raw = convert_dps_to_rps(f);
                let gyro: GyroData = GyroData {
                    gyro_rds: GYRO_CAL.apply(raw),
                };

                /* measure sample */
                match gyro.calculate() {
                    Some(d_g) => Measurement::valid(t_g, seq, d_g),
                    None => Measurement::invalid(t_g, seq, Status::OutOfRange),
                }
            }
            Err(e) => {
                error!("Failed to read gyro_dps: {:?}", e);
                Measurement::invalid(t_g, seq, Status::SensorError)
            }
        };

        /* handle calculated data (#31) */
        if let Some(a) = accel_m.value {
            info!("Accelerometer OK, {}", a.magnitude);
        } else {
            info!("Accelerometer Not Read");
        }

        if let Some(g) = gyro_m.value {
            info!("Gyroscope OK, {}", g.angular_rate_magnitude);
        } else {
            info!("Gyroscope Not Read");
        }
    }
}

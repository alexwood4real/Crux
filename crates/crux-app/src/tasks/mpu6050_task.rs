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
use embassy_time::Timer;
use log::{error, info};
use nav_core::accelerometer::AccelData;

/* Local Crates */
use crate::drivers::mpu6050_driver::MPU6050I2c;

/* Constants */
const GRAVITY: f32 = 9.80665;

#[embassy_executor::task]
pub async fn mpu6050_task(mut mpu6050: MPU6050I2c) -> ! {
    /* MPU 6050 task */
    loop {
        /* read samples */
        let a_measurements = match mpu6050.accel_g() {
            Ok(f) => convert_g_to_mps2(f),
            Err(e) => {
                error!("Failed to read acceleration fields: {:?}", e);
                Timer::after_millis(100).await;
                continue;
            }
        };

        match mpu6050.gyro_dps() {
            Ok([x, y, z]) => info!("gyro: x={} y={} z={}", x, y, z),
            Err(e) => error!("Failed to read gyro_dps: {:?}", e),
        }

        /* transfer samples */
        let accel: AccelData = AccelData {
            fields: a_measurements,
        };

        /* compute data */
        if let Some(accel_data) = accel.calculate() {
            info!(
                "Fields (x, y, z) m/s^2: ({}, {}, {})",
                accel_data.fields[0], accel_data.fields[1], accel_data.fields[2]
            );
            info!("Magnitude: {}", accel_data.magnitude);
            info!("Deviation from 1 g: {}", accel_data.deviation);
            info!(
                "Static Pitch Angle (Radians): {}",
                accel_data.static_pitch_angle
            );
            info!(
                "Static Roll Angle (Radians): {}",
                accel_data.static_roll_angle
            );
        } else {
            info!("Failed to read MPU 6050 accelerometer sample");
        }

        /* wait 100 ms before going again */
        Timer::after_millis(100).await;
    }
}

fn convert_g_to_mps2(f: [f32; 3]) -> [f32; 3] {
    let mps = f.map(|g| g * GRAVITY);
    mps
}

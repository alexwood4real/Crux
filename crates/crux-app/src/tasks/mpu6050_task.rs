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
use nav_core::{accelerometer::AccelData, gyroscope::GyroData};

/* Local Crates */
use crate::drivers::mpu6050_driver::MPU6050I2c;

/* Constants */
const GRAVITY: f32 = 9.80665;
const DEG_TO_RAD: f32 = core::f32::consts::PI / 180.0;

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

        let g_measurements = match mpu6050.gyro_dps() {
            Ok(f) => convert_dps_to_rps(f),
            Err(e) => {
                error!("Failed to read gyro_dps: {:?}", e);
                Timer::after_millis(100).await;
                continue;
            }
        };

        /* transfer samples */
        let accel: AccelData = AccelData {
            fields: a_measurements,
        };

        let gyro: GyroData = GyroData {
            gyro_rds: g_measurements,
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

        if let Some(gyro_data) = gyro.calculate() {
            info!(
                "Angular Velocity Vector (x, y, z) in rad / s: ({}, {}, {})",
                gyro_data.angular_velocity_vector[0],
                gyro_data.angular_velocity_vector[1],
                gyro_data.angular_velocity_vector[2]
            );
            info!(
                "Angular Velocity Magnitude: {}",
                gyro_data.angular_rate_magnitude
            );
        } else {
            info!("Failed to read MPU 6050 gyroscope sample");
        }

        /* wait 100 ms before going again */
        Timer::after_millis(100).await;
    }
}

fn convert_dps_to_rps(f: [f32; 3]) -> [f32; 3] {
    let rps = f.map(|a| a * DEG_TO_RAD);
    rps
}

fn convert_g_to_mps2(f: [f32; 3]) -> [f32; 3] {
    let mps = f.map(|g| g * GRAVITY);
    mps
}

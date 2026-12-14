/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * accelerometer.rs
 *
 * Description:
 * Handler to process acceleration data in the X, Y, Z directions
 **************************************************************/

pub mod deviation;
pub mod static_pitch;
pub mod static_roll;

pub use deviation::calculate_deviation;
pub use static_pitch::{calculate_static_pitch_enu, calculate_static_pitch_ned};
pub use static_roll::calculate_static_roll;

use crate::math::magnitude::calculate_magnitude;

/* holds initial gravity data */
pub struct AccelData {
    pub fields: [f32; 3], /* (x, y, z) in m/s^2 */
}

/* holds calculated accelerometer data */
pub struct AccelerometerData {
    pub fields: [f32; 3],        /* (x, y, z) in m/s^2 */
    pub magnitude: f32,          /* acceleration magnitude in m/s^2 */
    pub deviation: f32,          /* deviation from 1 g */
    pub static_pitch_angle: f32, /* static pitch angle of object (Radians) */
    pub static_roll_angle: f32,  /* static roll angle of object (Radians) */
}

/* calculate data from initial accelerometer readings */
impl AccelData {
    pub fn calculate(&self) -> Option<AccelerometerData> {
        let [x, y, z] = self.fields;
        let mag = calculate_magnitude([x, y, z]);
        let d = calculate_deviation(mag);
        let sp = calculate_static_pitch_ned([x, y, z]);
        let sr = calculate_static_roll(y, z);

        Some(AccelerometerData {
            fields: [x, y, z],
            magnitude: mag,
            deviation: d,
            static_pitch_angle: sp,
            static_roll_angle: sr,
        })
    }
}

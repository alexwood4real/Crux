/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * gyroscope.rs
 *
 * Description:
 * Handler to process gyroscope data in the X, Y, Z directions
 **************************************************************/

pub mod calibration;

use crate::math::magnitude::calculate_magnitude;

/* holds initial gyroscope data */
pub struct GyroData {
    pub gyro_rds: [f32; 3], /* (x, y, z) in radians / sec */
}

/* holds calculated gyroscope data */
#[derive(Clone, Copy)]
pub struct GyroscopeData {
    pub angular_velocity_vector: [f32; 3], /* angular velocity in rad / sec */
    pub angular_rate_magnitude: f32,       /* angular magnitude in rad / sec */
}

/* calculate data from initial gyroscope readings */
impl GyroData {
    pub fn calculate(&self) -> Option<GyroscopeData> {
        /* check for bad sample */
        if !self.gyro_rds.iter().all(|v| v.is_finite()) {
            return None;
        }

        /* unwrap values from gyro */
        let av = self.gyro_rds;

        /* collect gyro data */
        let mag = calculate_magnitude(av);

        /* verify calculated values */
        let outputs = [mag];
        if !outputs.iter().all(|v| v.is_finite()) {
            return None;
        }

        Some(GyroscopeData {
            angular_velocity_vector: av,
            angular_rate_magnitude: mag,
        })
    }
}

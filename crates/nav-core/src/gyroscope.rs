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

 use crate::math::magnitude::calculate_magnitude;

 /* holds initial gyroscope data */
 pub struct GyroData {
    pub gyro_rds: [f32; 3] /* (x, y, z) in radians / sec */
 }

 /* holds calculated gyroscope data */
 pub struct GyroscopeData {
    pub angular_velocity_vector: [f32; 3],  /* angular velocity in rad / sec */
    pub angular_rate_magnitude: f32,        /* angular magnitude in rad / sec */
 }

 /* calculate data from initial gyroscope readings */
 impl GyroData {
    pub fn calculate(&self) -> Option<GyroscopeData> {
        let av = self.gyro_rds;
        let mag = calculate_magnitude(av);

        Some(GyroscopeData { 
            angular_velocity_vector: av,
            angular_rate_magnitude: mag, 
        })
    }
 }
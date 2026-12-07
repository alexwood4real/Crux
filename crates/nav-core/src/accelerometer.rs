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

 pub use deviation::calculate_deviation;

 use crate::math::magnitude::calculate_magnitude;

 /* holds initial gravity data */
 pub struct AccelData {
    pub fields: [f32; 3] /* (x, y, z) in m/s^2 */
 }

 /* holds calculated accelerometer data */
 pub struct AccelerometerData {
    pub fields: [f32; 3],  /* (x, y, z) in m/s^2 */
    pub magnitude: f32,    /* acceleration magnitude in m/s^2 */
    pub deviation: f32,    /* deviation from 1 g */
    //pub static_pitch: f32,
    //pub static_roll: f32,
    //pub gravity_vector_estimate: f32,
 }

 impl AccelData {
   pub fn calculate(&self) -> Option<AccelerometerData> {
      let [x, y, z] = self.fields;
      let mag = calculate_magnitude([x ,y, z]);
      let d = calculate_deviation(mag);

      Some(AccelerometerData { 
         fields: [x, y, z],
         magnitude: mag,
         deviation: d,
      })
   }
 }
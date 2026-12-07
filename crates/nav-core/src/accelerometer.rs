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

 /* holds initial gravity data */
 pub struct AccelData {
    pub fields: [f32; 3]
 }

 /* holds calculated accelerometer data */
 pub struct AccelerometerData {
    fields: [f32; 3],
    deviation: f32,
    static_pitch: f32,
    static_roll: f32,
    gravity_vector_estimate: f32,
 }
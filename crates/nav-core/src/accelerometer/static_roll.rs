/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * static_roll.rs
 *
 * Description:
 * The roll is the front-to-back tilt where one wing dips and
 * the other wing rises up
 *
 * Formula:
 * 
 * r = atan2(ay, az)
 *
 **************************************************************/
 use libm::atan2f;

 pub fn calculate_static_roll(ay: f32, az: f32) -> f32 {
    atan2f(ay, az)
 }

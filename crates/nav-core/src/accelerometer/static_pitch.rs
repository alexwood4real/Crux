/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * static_pitch.rs
 *
 * Description:
 * The pitch is the up-and-down tilt of the nose as the
 * plane rotates around its side-to-side axis
 *
 * Formula:
 * Aerospace (NED): Forward, Right, Down
 * p = atan2(-ax, sqrt(ay^2 + az^2))
 *
 * Robotics (ENU): East (right), North (forward), Up
 * p = atan2(ay, sqrt(ax^2 + az^2))
 *
 **************************************************************/
use libm::{atan2f, powf, sqrtf};

pub fn calculate_static_pitch_ned(f: [f32; 3]) -> f32 {
    let ax = f[0];
    let ay = f[1];
    let az = f[2];
    atan2f(-ax, sqrtf(powf(ay, 2.0) + powf(az, 2.0)))
}

pub fn calculate_static_pitch_enu(f: [f32; 3]) -> f32 {
    let ax = f[0];
    let ay = f[1];
    let az = f[2];
    atan2f(ay, sqrtf(powf(ax, 2.0) + powf(az, 2.0)))
}

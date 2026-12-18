/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * conversions.rs
 *
 * Description:
 * A collection of constants and equations used for converting
 * values into units that are to be used by nav-core
 *
 **************************************************************/

/* Constants */
pub const DEG_TO_RAD: f32 = core::f32::consts::PI / 180.0;
pub const GRAVITY: f32 = 9.80665;

/* Functions */
pub fn convert_dps_to_rps(f: [f32; 3]) -> [f32; 3] {
    let rps = f.map(|a| a * DEG_TO_RAD);
    rps
}

pub fn convert_g_to_mps2(f: [f32; 3]) -> [f32; 3] {
    let mps = f.map(|g| g * GRAVITY);
    mps
}

pub fn convert_gauss_to_microtesla(f: [i16; 3], s: f32) -> [f32; 3] {
    let ut = f.map(|g| (g as f32 / s) * 100.0);
    ut
}

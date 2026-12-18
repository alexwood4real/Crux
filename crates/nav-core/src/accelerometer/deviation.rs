/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * deviation.rs
 *
 * Description:
 * The magnitude of the acceleration is the measure of
 *
 * Formula:
 * Deviation from Gravity
 *
 * ∆a = a_mag - 1 g
 *
 **************************************************************/
use crate::math::conversions::GRAVITY;

pub fn calculate_deviation(a: f32) -> f32 {
    a - GRAVITY
}

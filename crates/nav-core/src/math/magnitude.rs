/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * magnitude.rs
 *
 * Description:
 * The magnitude of a given vector
 *
 * Formula:
 * Magnitude of a Vector
 *
 * F = sqrt(x^2 + y^2 + z^2)
 *
 **************************************************************/
use libm::{powf, sqrtf};

pub fn calculate_magnitude(f: [f32; 3]) -> f32 {
    let [x, y, z] = f;

    sqrtf(powf(x, 2.0) + powf(y, 2.0) + powf(z, 2.0))
}

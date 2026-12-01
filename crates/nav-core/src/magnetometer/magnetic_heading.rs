/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * magnetic_heading.rs
 *
 * Description:
 * The magnetic heading is your direction relative to magnetic north, 
 * read from your magnetic compass.
 *
 * Formula:
 * Derive:
 *
 * Bx = Bh * cos(t)
 * By = Bh * sin(t)
 * 
 *    By   Bh * cos(t)   cos(t)
 * => -- = ----------- = ------ = tan(t)
 *    Bx   Bh * sin(t)   sin(t)
 * 
 *                  / By \
 * thus, t = arctan|------|
 *                  \ Bx /
 * 
 * Sources:
 * https://airplaneacademy.com/whats-the-difference-between-true-and-magnetic-heading-explained/
 **************************************************************/
 use libm::atan2f;

 pub fn calculate_magnetic_heading(x: f32, y: f32) -> f32 {
    atan2f(y, x)
 }
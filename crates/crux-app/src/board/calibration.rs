/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * Crux
 *
 * FILE:
 * calibration.rs
 *
 * Description:
 * Location for the sensor reading calibrations
 **************************************************************/

/* Local Crates */
use nav_core::gyroscope::calibration::GyroCalibration;

/* Constants */
pub const GYRO_CAL: GyroCalibration = GyroCalibration {
    bias: [0.0; 3],
    scale: [1.0; 3],
};

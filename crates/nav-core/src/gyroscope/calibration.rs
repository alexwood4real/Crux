/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * calibration.rs
 *
 * Description:
 * Handles calibration for the gyroscope
 *
 * Formula:
 * Gyroscope Calibration
 *
 *
 *
 * Sources:
 * https://www.analog.com/media/en/technical-documentation/technical-articles/gyrocalibration_edn_eu_7_2010.pdf
 * https://learn.adafruit.com/adafruit-sensorlab-gyroscope-calibration
 **************************************************************/

#[derive(Clone, Copy)]
pub struct GyroCalibration {
    pub bias: [f32; 3],  /* rad / sec bias offset */
    pub scale: [f32; 3], /* rotation discrepancy */
}

impl GyroCalibration {
    pub const IDENTITY: Self = Self {
        bias: [0.0; 3],
        scale: [1.0; 3],
    };

    pub fn apply(&self, raw: [f32; 3]) -> [f32; 3] {
        [
            (raw[0] - self.bias[0]) * self.scale[0],
            (raw[1] - self.bias[1]) * self.scale[1],
            (raw[2] - self.bias[2]) * self.scale[2],
        ]
    }
}

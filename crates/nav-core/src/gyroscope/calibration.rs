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

#[cfg(test)]
mod tests {
    use super::*;

    /* set up test case type */
    struct TestCase {
        calibration: GyroCalibration,
        input: [f32; 3],
        expected: [f32; 3],
    }

    /* set up test cases */
    const TEST_CASES: [TestCase; 2] = [
        /* default calibration */
        TestCase { 
            calibration: GyroCalibration {
                bias: [0.0; 3],
                scale: [1.0; 3],
            },
            input: [0.1, -0.2, 0.3],
            expected: [
                0.1,  // (0.1 - 0.0) * 1.0 = 0.1
                -0.2, // (-0.2 - 0.0) * 1.0 = -0.2
                0.3,  // (0.3 - 0.0) * 1.0 = 0.3
            ],
        },
        /* defined calibration */
        TestCase { 
            calibration: GyroCalibration {
                bias: [0.1, 0.0, -0.1],
                scale: [2.0, 1.0, 0.5],
            },
            input: [0.3, 0.5, 0.1],
            expected : [
                0.4, // (0.3 - 0.1) * 2.0 = 0.4
                0.5, // (0.5 - 0.0) * 1.0 = 0.5
                0.1, // (0.1 + 0.1) * 0.5 = 0.1
            ],
        },
    ];

    /* verify the calibration is applied to a given input as expected */
    #[test]
    fn test_apply() {
        /* iterate through the test cases */
        for test_idx in 0..2 {
            /* set the calibration */
            let c = TEST_CASES[test_idx].calibration;

            /* set the input */
            let input = TEST_CASES[test_idx].input;

            /* set the expected output */
            let expected = TEST_CASES[test_idx].expected;

            /* run fut */
            let output = c.apply(input);

            /* verify the expected output */
            for idx in 0..3 {
                assert!(output[idx] - expected[idx] < 1e-6);
            }
        }
    }
}
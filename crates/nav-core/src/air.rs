/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * air.rs
 *
 * Description:
 * Handler to process air data from
 * temperature, pressure, and humidity
 **************************************************************/

pub mod altitude;

pub use altitude::calculate_altitude;

use crate::psychometric::{PsychometricData, calculate_psychometric};
use core::ops::RangeInclusive;

/* operating ranges */
const TEMP_RANGE_C: RangeInclusive<f32> = -40.0..=85.0;
const PRES_RANGE_PA: RangeInclusive<f32> = 30_000.0..=110_000.0;

/* holds initial baro reading data */
pub struct BaroData {
    pub temperature: f32,      /* °C */
    pub pressure: f32,         /* Pascals */
    pub humidity: Option<f32>, /* % water vapor in air  */
}

/* holds calculated air data */
#[derive(Clone, Copy)]
pub struct AirData {
    pub temperature: f32,                        /* °C */
    pub pressure: f32,                           /* Pascals */
    pub altitude: f32,                           /* Altitude (ft) */
    pub psychometrics: Option<PsychometricData>, /* Weather Data */
}

/* calculate data from initial baro readings */
impl BaroData {
    pub fn calculate(&self) -> Option<AirData> {
        /* check for bad sample */
        if !TEMP_RANGE_C.contains(&self.temperature) || !PRES_RANGE_PA.contains(&self.pressure) {
            return None;
        }

        /* unwrap values from baro */
        let temp: f32 = self.temperature;
        let pres: f32 = self.pressure;

        /* collect air data */
        let alt: f32 = calculate_altitude(pres);

        /* verify psychometric if available */
        let psych: Option<PsychometricData> = self
            .humidity
            .and_then(|h| calculate_psychometric(temp, pres, h));

        /* verify calculated values */
        if !alt.is_finite() {
            return None;
        }

        Some(AirData {
            temperature: temp,
            pressure: pres,
            altitude: alt,
            psychometrics: psych,
        })
    }
}

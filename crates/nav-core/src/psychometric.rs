/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * psychometric.rs
 *
 * Description:
 * Handler to process psychometric data from
 * temperature, pressure, and humidity
 **************************************************************/

pub mod absolute_humidity;
pub mod air_denisty;
pub mod dew_point;
pub mod enthalpy;
pub mod heat_index;
pub mod mixing_ratio;
pub mod saturation_vapor_pressure;
pub mod specific_humidity;
pub mod vapor_pressure;
pub mod vapor_pressure_deficit;
pub mod wet_bulb;

pub use absolute_humidity::calculate_absolute_humidity;
pub use air_denisty::calculate_air_density;
pub use dew_point::calculate_dew_point;
pub use enthalpy::calculate_enthalpy;
pub use heat_index::calculate_heat_index;
pub use mixing_ratio::calculate_mixing_ratio;
pub use saturation_vapor_pressure::calculate_saturation_vapor_pressure;
pub use specific_humidity::calculate_specific_humidity;
pub use vapor_pressure::calculate_vapor_pressure;
pub use vapor_pressure_deficit::calculate_vapor_pressure_deficit;
pub use wet_bulb::calculate_wet_bulb;

use core::ops::RangeInclusive;

/* operating ranges */
const HUM_RANGE_PCT: RangeInclusive<f32> = 0.0..=100.5;

/* holds calculated psychometric data */
#[derive(Clone, Copy)]
pub struct PsychometricData {
    pub humidity: f32,                  /* % water vapor in air  */
    pub saturation_vapor_pressure: f32, /* Hectopascals (hPa) */
    pub vapor_pressure: f32,            /* Vapor Pressure (hPa) */
    pub dew_point: f32,                 /* Dew Point °C */
    pub vapor_pressure_deficit: f32,    /* Vapor Pressure Deficit (hpa) */
    pub absolute_humidity: f32,         /* Absolute Humidity (g/m^3) */
    pub mixing_ratio: f32,              /* Mixing Ratio (g water / kg dry air) */
    pub specific_humidity: f32,         /* Specific Humidity (kg / kg) */
    pub air_density: f32,               /* Air Density (kg / m^3) */
    pub enthalpy: f32,                  /* Enthalpy (kJ / kg dry air) */
    pub wet_bulb: f32,                  /* Wet Bulb (°C) */
    pub heat_index: f32,                /* Heat Index (°F) */
}

pub fn calculate_psychometric(t: f32, p: f32, h: f32) -> Option<PsychometricData> {
    /* check for bad sample */
    if !HUM_RANGE_PCT.contains(&h) {
        return None;
    }

    /* collect psychometric data */
    let svp: f32 = calculate_saturation_vapor_pressure(t);
    let vp: f32 = calculate_vapor_pressure(svp, h);
    let dp: f32 = calculate_dew_point(vp);
    let vpd: f32 = calculate_vapor_pressure_deficit(svp, vp);
    let ah: f32 = calculate_absolute_humidity(t, vp);
    let mr: f32 = calculate_mixing_ratio(p, vp);
    let sh: f32 = calculate_specific_humidity(mr);
    let ad: f32 = calculate_air_density(p, t, vp);
    let ent: f32 = calculate_enthalpy(t, mr);
    let wb: f32 = calculate_wet_bulb(h, t);
    let hi: f32 = calculate_heat_index(t, h);

    /* verify calculated values */
    let outputs = [svp, vp, dp, vpd, ah, mr, sh, ad, ent, wb, hi];
    if !outputs.iter().all(|v| v.is_finite()) {
        return None;
    }

    Some(PsychometricData {
        humidity: h,
        saturation_vapor_pressure: svp,
        vapor_pressure: vp,
        dew_point: dp,
        vapor_pressure_deficit: vpd,
        absolute_humidity: ah,
        mixing_ratio: mr,
        specific_humidity: sh,
        air_density: ad,
        enthalpy: ent,
        wet_bulb: wb,
        heat_index: hi,
    })
}

/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * magnetometer.rs
 *
 * Description:
 * Handler to process magnetic data in the X, Y, Z directions
 **************************************************************/

pub mod horizontal_magnitude;
pub mod inclination;
pub mod magnetic_heading;
pub mod magnitude;

pub use horizontal_magnitude::calculate_horizontal_magnitude;
pub use inclination::calculate_inclination;
pub use magnetic_heading::calculate_magnetic_heading;
pub use magnitude::calculate_magnitude;

/* holds initial mag reading data */
pub struct FieldData {
    pub fields: [f32; 3], /* Magnetic Fields (microTeslas) */
}

/* holds calculated magnetometer data */
pub struct MagnetometerData {
    pub fields: [f32; 3],          /* Magnetic Fields (microTeslas) */
    pub magnitude: f32,            /* Total Magnetic Field Strength (microTeslas) */
    pub horizontal_magnitude: f32, /* Horizontal Magnetic Field Strength (microTeslas) */
    pub inclination: f32,          /* Inclination (Radians) */
    pub magnetic_heading: f32,     /* Magnetic Heading (Radians) */
}

/* calcualte data from initial field readings */
impl FieldData {
    pub fn calculate(&self) -> Option<MagnetometerData> {
        /* convert field values from Gauss to microTeslas */
        let [x, y, z]: [f32; 3] = self.fields;

        /* collect data */
        let mag: f32 = calculate_magnitude([x, y, z]);
        let hmag: f32 = calculate_horizontal_magnitude([x, y]);
        let i: f32 = calculate_inclination(z, hmag);
        let mh: f32 = calculate_magnetic_heading(x, y);

        Some(MagnetometerData {
            fields: [x, y, z],
            magnitude: mag,
            horizontal_magnitude: hmag,
            inclination: i,
            magnetic_heading: mh,
        })
    }
}

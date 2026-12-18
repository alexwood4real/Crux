/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * Crux
 *
 * FILE:
 * bme280_task.rs
 *
 * Description:
 * Task that reads and processes data from BME 280
 **************************************************************/

/* Public Crates */
use bme280::spi::BME280;
use embassy_time::{Duration, Instant, Ticker};
use log::{error, info};
use nav_core::{
    air::{AirData, BaroData},
    measurement::{Measurement, Status},
    time::Timestamp,
};

/* Local Crates */
use crate::board::sensors::BME_280_HZ;
use crate::drivers::bme280_driver::BME280Spi;

#[embassy_executor::task]
pub async fn bme280_task(mut bme280: BME280<BME280Spi>) -> ! {
    /* create time keeping */
    let mut ticker = Ticker::every(Duration::from_hz(BME_280_HZ));
    let mut seq: u32 = 0;

    /* BME 280 task */
    loop {
        /* update time before reading */
        ticker.next().await;
        seq = seq.wrapping_add(1);

        /* read data from a single sample */
        let t = Timestamp(Instant::now().as_micros());
        let air_m: Measurement<AirData> = match bme280.measure(&mut embassy_time::Delay) {
            Ok(m) => {
                /* convert sample to readable data */
                let baro: BaroData = BaroData {
                    temperature: m.temperature,
                    pressure: m.pressure,
                    humidity: Some(m.humidity),
                };

                /* measure sample */
                match baro.calculate() {
                    Some(d) => Measurement::valid(t, seq, d),
                    None => Measurement::invalid(t, seq, Status::OutOfRange),
                }
            }
            Err(e) => {
                error!("Failed to read BME280 data: {:?}", e);
                Measurement::invalid(t, seq, Status::SensorError)
            }
        };

        /* handle calculated data (#31) */
        if let Some(air) = air_m.value {
            info!("Air Data OK");

            if let Some(ps) = air.psychometrics {
                info!("Humidity: {}", ps.humidity);
            } else {
                info!("Psychometric Data Not Read");
            }
        } else {
            info!("Air Data Not Read");
        }
    }
}

/**************************************************************
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * nav-core
 *
 * FILE:
 * measurement.rs
 *
 * Description:
 * Field to handle the collection of data and its validity
 **************************************************************/

use crate::time::Timestamp;

/* describes error type of sample */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Valid,
    OutOfRange,
    SensorError,
}

/* holds the time of calculated sample */
#[derive(Clone, Copy)]
pub struct Measurement<T> {
    pub time: Timestamp,  /* when the sample was taken */
    pub sequence: u32,    /* Measurement sample counter for dropped samples */
    pub status: Status,   /* status of sample */
    pub value: Option<T>, /* Measurement of sample */
}

impl<T> Measurement<T> {
    pub fn valid(t: Timestamp, seq: u32, v: T) -> Self {
        Self {
            time: t,
            sequence: seq,
            status: Status::Valid,
            value: Some(v),
        }
    }

    pub fn invalid(t: Timestamp, seq: u32, s: Status) -> Self {
        Self {
            time: t,
            sequence: seq,
            status: s,
            value: None,
        }
    }
}

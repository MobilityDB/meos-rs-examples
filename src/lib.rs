/*****************************************************************************
 *
 * This MobilityDB code is provided under The PostgreSQL License.
 * Copyright (c) 2020-2026, Université libre de Bruxelles and MobilityDB
 * contributors
 *
 * Permission to use, copy, modify, and distribute this software and its
 * documentation for any purpose, without fee, and without a written
 * agreement is hereby granted, provided that the above copyright notice and
 * this paragraph and the following two paragraphs appear in all copies.
 *
 * IN NO EVENT SHALL UNIVERSITE LIBRE DE BRUXELLES BE LIABLE TO ANY PARTY FOR
 * DIRECT, INDIRECT, SPECIAL, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, INCLUDING
 * LOST PROFITS, ARISING OUT OF THE USE OF THIS SOFTWARE AND ITS DOCUMENTATION,
 * EVEN IF UNIVERSITE LIBRE DE BRUXELLES HAS BEEN ADVISED OF THE POSSIBILITY
 * OF SUCH DAMAGE.
 *
 * UNIVERSITE LIBRE DE BRUXELLES SPECIFICALLY DISCLAIMS ANY WARRANTIES,
 * INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY
 * AND FITNESS FOR A PARTICULAR PURPOSE. THE SOFTWARE PROVIDED HEREUNDER IS ON
 * AN "AS IS" BASIS, AND UNIVERSITE LIBRE DE BRUXELLES HAS NO OBLIGATIONS TO
 * PROVIDE MAINTENANCE, SUPPORT, UPDATES, ENHANCEMENTS, OR MODIFICATIONS.
 *
 *****************************************************************************/

//! What several example programs share.

use std::{
    collections::HashMap,
    ffi::{c_char, CStr, CString},
    fs::File,
    process,
    ptr::{addr_of_mut, null},
    time::Instant,
};

use csv::{ReaderBuilder, StringRecord};
use meos::{sys, MeosEnum as _, TGeogPoint, TGeomPoint, TInstant, TSequence, Temporal};

/// Reads a string MEOS allocated and frees it, as #take_meos_string of the crate does.
///
/// # Safety
///
/// `string` is a string MEOS allocated, which nothing uses after the call.
pub unsafe fn text(string: *mut c_char) -> String {
    assert!(!string.is_null(), "MEOS returns no text");
    let text = unsafe { CStr::from_ptr(string) }
        .to_str()
        .unwrap()
        .to_owned();
    unsafe { sys::meos_free(string.cast()) };
    text
}

/// The MF-JSON of a temporal value with its bounding box, indented, with 6 decimals, naming
/// the spatial reference system when `srs` states one.
pub fn mfjson(temporal: &impl Temporal, srs: Option<&str>) -> String {
    let srs = srs.map(|name| CString::new(name).unwrap());
    let srs = srs.as_ref().map_or(null(), |name| name.as_ptr());
    let mut size = 0;
    unsafe {
        text(sys::temporal_as_mfjson(
            temporal.inner(),
            1,
            3,
            6,
            srs,
            addr_of_mut!(size),
        ))
    }
}

/// Prints the time elapsed since `start`.
pub fn print_elapsed(start: Instant) {
    let seconds = start.elapsed().as_secs_f64();
    println!("The program took {seconds:.6} seconds to execute");
}

/// Calls `each` on every record of a CSV file with its number, from 1, and returns the number
/// of records read and of records ignored because one of the `fields` values is missing.
pub fn read_csv(
    path: &str,
    fields: usize,
    mut each: impl FnMut(usize, &StringRecord),
) -> (usize, usize) {
    let file = File::open(path).unwrap_or_else(|_| {
        println!("Error opening input file");
        process::exit(1);
    });
    let (mut records, mut nulls) = (0, 0);
    for record in ReaderBuilder::new()
        .flexible(true)
        .from_reader(file)
        .records()
    {
        let record = record.unwrap_or_else(|_| {
            println!("Error reading input file");
            process::exit(1);
        });
        if record.len() != fields || record.iter().any(str::is_empty) {
            println!("Record with missing values ignored");
            nulls += 1;
            continue;
        }
        records += 1;
        each(records, &record);
    }
    (records, nulls)
}

/// The sequence of the instants with linear interpolation, its first and last instants included.
/// #new of `TSequence` leaves the last instant out, so this calls the function of `meos::sys`.
pub fn sequence<S: TSequence>(instants: &[S::TI]) -> S {
    let mut instants: Vec<_> = instants
        .iter()
        .map(|instant| instant.inner_as_tinstant().cast_mut())
        .collect();
    let count = i32::try_from(instants.len()).unwrap();
    let sequence =
        unsafe { sys::tsequence_make(instants.as_mut_ptr(), count, true, true, sys::LINEAR, true) };
    assert!(!sequence.is_null(), "MEOS makes no sequence");
    S::from_inner(sequence)
}

/// One AIS record. The coordinates are WGS84 longitude and latitude; they, the speed over
/// ground (SOG) and the timestamp, in UTC, are the text of the file, which MEOS reads.
pub struct AisRecord<'a> {
    pub t: &'a str,
    pub mmsi: i32,
    pub latitude: &'a str,
    pub longitude: &'a str,
    pub sog: &'a str,
}

impl AisRecord<'_> {
    /// The text of the temporal instant holding the location of the ship.
    pub fn location(&self) -> String {
        format!(
            "SRID=4326;Point({} {})@{}",
            self.longitude, self.latitude, self.t
        )
    }

    /// The text of the temporal instant holding the speed over ground of the ship.
    pub fn speed(&self) -> String {
        format!("{}@{}", self.sog, self.t)
    }
}

/// Calls `each` on every record of data/ais_instants.csv, as `read_csv` does.
pub fn read_ais(mut each: impl FnMut(usize, &AisRecord)) -> (usize, usize) {
    read_csv("data/ais_instants.csv", 5, |n, record| {
        let record = AisRecord {
            t: &record[0],
            mmsi: record[1].parse().unwrap(),
            latitude: &record[2],
            longitude: &record[3],
            sog: &record[4],
        };
        each(n, &record);
    })
}

/// Calls `each` on every record of data/berlinmod_trips.csv and its trip, read from its HexWKB,
/// as `read_csv` does.
pub fn read_trips(mut each: impl FnMut(&StringRecord, TGeomPoint)) -> (usize, usize) {
    read_csv("data/berlinmod_trips.csv", 5, |_, record| {
        each(record, TGeomPoint::from_hexwkb(&record[4]).unwrap());
    })
}

/// The number of instants a streamed trip holds when it is sent.
pub const BATCH_INSTANTS: i32 = 1000;
/// The number of instants a streamed trip keeps when it is restarted.
const KEEP_INSTANTS: i32 = 2;
/// The maximum number of ships in the input file.
pub const MAX_TRIPS: usize = 5;

/// The expandable sequence of a ship. `Temporal::append_instant` returns a new value for each
/// instant; this one has room for a batch of instants and `temporal_append_tinstant` extends it
/// in place, so the program calls the functions of `meos::sys`.
struct Stream(*mut sys::Temporal);

impl Stream {
    fn new(instant: &TGeogPoint) -> Self {
        let mut instants = [instant.inner().cast::<sys::TInstant>().cast_mut()];
        let sequence = unsafe {
            sys::tsequence_make_exp(
                instants.as_mut_ptr(),
                1,
                BATCH_INSTANTS,
                true,
                true,
                sys::LINEAR,
                false,
            )
        };
        assert!(!sequence.is_null(), "MEOS makes no sequence");
        Self(sequence.cast())
    }

    fn append(&mut self, instant: &TGeogPoint) {
        // The result replaces the sequence, which MEOS frees when it makes a larger one
        self.0 = unsafe {
            sys::temporal_append_tinstant(
                self.0,
                instant.inner().cast(),
                sys::LINEAR,
                0.0,
                null(),
                true,
            )
        };
        assert!(!self.0.is_null(), "MEOS appends no instant");
    }

    fn is_full(&self) -> bool {
        unsafe { sys::temporal_num_instants(self.0) == BATCH_INSTANTS }
    }

    /// The text of the sequence, which is then restarted with its last instants.
    fn send(&mut self) -> String {
        let mut size = 0;
        let sent = unsafe { text(sys::tsequence_out(self.0.cast(), 15, addr_of_mut!(size))) };
        unsafe { sys::tsequence_restart(self.0.cast(), KEEP_INSTANTS) };
        sent
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe { sys::meos_free(self.0.cast()) };
    }
}

/// Appends each AIS record to the expandable sequence of its ship. Each time a sequence holds
/// `BATCH_INSTANTS` instants, calls `send` with the ship and the text of the sequence, prints a
/// `*` and restarts the sequence with its last instants. Returns the number of records read, of
/// records ignored and of calls of `send`.
pub fn stream_ais(mut send: impl FnMut(i32, &str)) -> (usize, usize, usize) {
    let mut trips: HashMap<i32, Stream> = HashMap::new();
    let mut writes = 0;
    let (records, nulls) = read_ais(|_, record| {
        let instant: TGeogPoint = record.location().parse().unwrap();
        let Some(trip) = trips.get_mut(&record.mmsi) else {
            if trips.len() == MAX_TRIPS {
                print!("The maximum number of ships in the input file is bigger than {MAX_TRIPS}");
                process::exit(1);
            }
            trips.insert(record.mmsi, Stream::new(&instant));
            return;
        };
        if trip.is_full() {
            send(record.mmsi, &trip.send());
            writes += 1;
            print!("*");
        }
        trip.append(&instant);
    });
    (records, nulls, writes)
}

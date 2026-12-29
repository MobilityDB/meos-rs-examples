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

//! Port of `meos/examples/03_ais_assemble.c`: the AIS records of data/ais_instants.csv are
//! assembled into one trip and one speed over ground (SOG) per ship, written to
//! `data/ais_trips_new.csv`. #read_ais of `common` reads the records.

use std::{fs::File, io::Write as _, process, time::Instant};

use common::{print_elapsed, read_ais, sequence, MAX_TRIPS};
use meos::{
    TFloat, TFloatInstant, TFloatSequence, TGeoTrait as _, TGeogPoint, TGeogPointInstant,
    TGeogPointSequence, Temporal as _,
};

/// The number of instants of which one prints a `*`.
const BATCH_INSTANTS: usize = 10000;

/// A ship and the instants of its location and of its speed over ground.
struct Trip {
    mmsi: i32,
    locations: Vec<TGeogPointInstant>,
    speeds: Vec<TFloatInstant>,
}

fn main() {
    let start = Instant::now();
    let mut trips: Vec<Trip> = Vec::new();
    println!("Reading the instants (one '*' marker every {BATCH_INSTANTS} instants)");
    let (records, nulls) = read_ais(|n, record| {
        if n % BATCH_INSTANTS == 0 {
            print!("*");
        }
        let place = trips.iter().position(|trip| trip.mmsi == record.mmsi);
        let place = place.unwrap_or_else(|| {
            if trips.len() == MAX_TRIPS {
                print!("The maximum number of ships in the input file is bigger than {MAX_TRIPS}");
                process::exit(1);
            }
            trips.push(Trip {
                mmsi: record.mmsi,
                locations: Vec::new(),
                speeds: Vec::new(),
            });
            trips.len() - 1
        });
        let location = record.location().parse().unwrap();
        let sog = record.speed().parse().unwrap();
        let (TGeogPoint::Instant(location), TFloat::Instant(sog)) = (location, sog) else {
            unreachable!("a value at a timestamp is an instant")
        };
        trips[place].locations.push(location);
        trips[place].speeds.push(sog);
    });
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");
    println!("{} trips read.", trips.len());

    let mut file = File::create("data/ais_trips_new.csv").unwrap();
    writeln!(file, "mmsi,trip,sog").unwrap();
    for Trip {
        mmsi,
        locations,
        speeds,
    } in &trips
    {
        let trip: TGeogPointSequence = sequence(locations);
        let sog: TFloatSequence = sequence(speeds);
        println!(
            "MMSI: {mmsi}, Number of input instants: {}",
            locations.len()
        );
        println!(
            "  Trip -> Number of instants: {}, Distance travelled {:.6}",
            trip.num_instants(),
            trip.length()
        );
        println!(
            "  SOG -> Number of instants: {}, Time-weighted average {:.6}",
            sog.num_instants(),
            sog.tw_avg()
        );
        writeln!(file, "{mmsi},{trip:.6},{sog:.6}").unwrap();
    }
    print_elapsed(start);
}

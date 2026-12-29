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

//! Port of `meos/examples/03_berlinmod_assemble.c`: the instants of data/berlinmod_instants.csv,
//! which 05_berlinmod_disassemble writes, are assembled into one trip per trip identifier,
//! written to `data/berlinmod_trips_new.csv`.
//! #read_csv of `common` reads the records.

use std::{collections::HashMap, fs::File, io::Write as _, time::Instant};

use common::{print_elapsed, read_csv, sequence};
use meos::{
    MeosEnum as _, TGeoTrait as _, TGeomPoint, TGeomPointInstant, TGeomPointSequence, WKBVariant,
};

/// The number of instants of which one prints a `*`.
const BATCH_INSTANTS: usize = 1000;

/// The values of a trip record as the file states them, and its instants.
struct Trip {
    tripid: String,
    vehid: String,
    day: String,
    seq: String,
    instants: Vec<TGeomPointInstant>,
}

fn main() {
    let start = Instant::now();
    // The trips in the order they first appear, and the place of each identifier
    let mut trips: Vec<Trip> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    println!("Reading the instants (one '*' marker every {BATCH_INSTANTS} instants)");
    let (records, nulls) = read_csv("data/berlinmod_instants.csv", 6, |n, record| {
        if n % BATCH_INSTANTS == 0 {
            print!("*");
        }
        let place = *places.entry(record[0].to_owned()).or_insert_with(|| {
            trips.push(Trip {
                tripid: record[0].to_owned(),
                vehid: record[1].to_owned(),
                day: record[2].to_owned(),
                seq: record[3].to_owned(),
                instants: Vec::new(),
            });
            trips.len() - 1
        });
        // The point states its coordinate system, 3857, and the timestamp its time zone offset
        let instant = format!("{}@{}", &record[4], &record[5]).parse().unwrap();
        let TGeomPoint::Instant(instant) = instant else {
            unreachable!("a point at a timestamp is an instant")
        };
        trips[place].instants.push(instant);
    });
    println!("\n{records} records read from file 'berlinmod_instants.csv'.");
    println!("{nulls} incomplete records ignored.");
    println!("{} trips read.", trips.len());

    println!("Assembled trips written to file 'berlinmod_trips_new.csv'");
    let mut file = File::create("data/berlinmod_trips_new.csv").unwrap();
    writeln!(file, "tripid,vehid,day,seqno,trip").unwrap();
    for trip in &trips {
        let assembled: TGeomPointSequence = sequence(&trip.instants);
        println!(
            "TripId: {}, Number of input instants: {}, Distance travelled {:.6}",
            trip.tripid,
            trip.instants.len(),
            assembled.length()
        );
        let hexwkb = TGeomPoint::Sequence(assembled).as_hexwkb(WKBVariant::Extended);
        writeln!(
            file,
            "{},{},{},{},{hexwkb}",
            trip.tripid, trip.vehid, trip.day, trip.seq
        )
        .unwrap();
    }
    print_elapsed(start);
}

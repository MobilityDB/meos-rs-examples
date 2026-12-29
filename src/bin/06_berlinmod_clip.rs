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

//! Port of `meos/examples/06_berlinmod_clip.c`: the trips of data/berlinmod_trips.csv are clipped
//! to the communes of Brussels, and the distance in km each vehicle travels in each commune,
//! inside and outside the region is printed as a table.
//! #read_trips of `common` reads the trips.

use std::time::Instant;

use common::{print_elapsed, read_csv, read_trips};
use geos::Geometry;
use meos::{TGeoTrait as _, TGeomPoint};

const NUM_VEHICLES: usize = 5;
const NUM_COMMUNES: usize = 19;
/// The columns of the table: the total, one per commune, then the distance inside and outside.
const INSIDE: usize = NUM_COMMUNES + 1;
const OUTSIDE: usize = NUM_COMMUNES + 2;

/// The distance of each vehicle, a row each, and of all of them, the last row.
type Distances = [[f64; OUTSIDE + 1]; NUM_VEHICLES + 1];

/// Prints the table, its communes where no vehicle travels left out.
fn print_distances(distances: &Distances) {
    let total = &distances[NUM_VEHICLES];
    let communes: Vec<usize> = (1..=NUM_COMMUNES).filter(|j| total[*j] != 0.0).collect();
    // A rule of nine characters for each of the columns `from` to `to` with a distance
    let rule = |from: usize, to: usize| {
        "---------".repeat((from..=to).filter(|j| total[*j] != 0.0).count())
    };
    println!("\n                --{}", rule(1, INSIDE));
    println!("                | Communes");
    println!("    --------------{}", rule(1, INSIDE));
    let header: String = communes.iter().map(|j| format!("   {j:2}   ")).collect();
    println!("Veh | Distance | {header}|  Inside | Outside");
    println!("{}", rule(0, OUTSIDE));
    for (i, row) in distances.iter().enumerate() {
        if i < NUM_VEHICLES {
            print!(" {:2} | {:8.3} |", i + 1, row[0]);
        } else {
            print!("{}\n    | {:8.3} |", rule(0, OUTSIDE), row[0]);
        }
        for j in &communes {
            print!(" {:7.3}", row[*j]);
        }
        println!(" | {:7.3} | {:7.3}", row[INSIDE], row[OUTSIDE]);
    }
    println!("{}\n", rule(0, OUTSIDE));
}

fn main() {
    let start = Instant::now();
    let mut communes = Vec::new();
    let (records, _) = read_csv("data/brussels_communes.csv", 4, |_, record| {
        communes.push(Geometry::new_from_hex(record[3].as_bytes()).unwrap());
    });
    println!("{records} commune records read");
    let mut region = None;
    read_csv("data/brussels_region.csv", 2, |_, record| {
        region = Some(Geometry::new_from_hex(record[1].as_bytes()).unwrap());
    });
    let region = region.expect("the file holds the region");
    println!("Brussels region record read");

    let mut distances: Distances = [[0.0; OUTSIDE + 1]; NUM_VEHICLES + 1];
    println!("Processing trip records (one '*' marker per trip)");
    let (records, _) = read_trips(|record, trip| {
        print!("*");
        let vehicle: usize = record[1].parse().unwrap();
        // Adds the length of a part of the trip in km to a column, for the vehicle and in total
        let mut add = |column: usize, part: &TGeomPoint| {
            let distance = part.length() / 1000.0;
            distances[vehicle - 1][column] += distance;
            distances[NUM_VEHICLES][column] += distance;
        };
        add(0, &trip);
        for (i, commune) in communes.iter().enumerate() {
            if let Some(part) = trip.at_geometry(commune) {
                add(i + 1, &part);
                add(INSIDE, &part);
            }
        }
        if let Some(part) = trip.minus_geometry(&region) {
            add(OUTSIDE, &part);
        }
    });
    println!("\n{records} trip records read.\n");
    print_distances(&distances);
    print_elapsed(start);
}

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

//! Port of `meos/examples/08_berlinmod_simplify.c`: the trips of data/berlinmod_trips.csv are
//! simplified with the Douglas-Peucker algorithm, over the spatial distance (DP) and over the
//! synchronized distance (SED), and the number of instants of each is printed.
//! #read_trips of `common` reads the trips.

use std::time::Instant;

use common::{print_elapsed, read_trips};
use meos::Temporal as _;

/// The distance used for the simplification.
const DELTA_DISTANCE: f64 = 2.0;

fn main() {
    let start = Instant::now();
    // The C program prints the trips once it has read them all
    let mut lines = Vec::new();
    let (records, nulls) = read_trips(|record, trip| {
        lines.push(format!(
            "Vehicle: {}, Date: {}, Seq: {}, No. of instants: {}, \
             No. of instants DP: {}, No. of instants SED: {}",
            &record[1],
            &record[2],
            &record[3],
            trip.num_instants(),
            trip.douglas_peucker_simplify(DELTA_DISTANCE, false)
                .num_instants(),
            trip.douglas_peucker_simplify(DELTA_DISTANCE, true)
                .num_instants()
        ));
    });
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");
    println!("{}", lines.join("\n"));
    print_elapsed(start);
}

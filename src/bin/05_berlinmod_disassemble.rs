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

//! Port of `meos/examples/05_berlinmod_disassemble.c`: the trips of data/berlinmod_trips.csv are
//! disassembled into their instants, written to `data/berlinmod_instants.csv` in the order of
//! their timestamps.
//! #read_trips of `common` reads the trips.

use std::{fs::File, io::Write as _, time::Instant};

use common::{print_elapsed, read_trips};
use meos::{TGeoTrait as _, Temporal as _};

fn main() {
    let start = Instant::now();
    // The timestamp of each instant and its line in the output file
    let mut lines = Vec::new();
    let (records, _) = read_trips(|record, trip| {
        let (tripid, vehid, day, seq) = (&record[0], &record[1], &record[2], &record[3]);
        for instant in trip.instants() {
            // The text of an instant is its point, an @ and its timestamp
            let point = instant.as_ewkt(6).replace('@', ",");
            let line = format!("{tripid},{vehid},{day},{seq},{point}");
            lines.push((instant.start_timestamptz(), line));
        }
    });
    // The sort is stable: instants at the same timestamp keep the order of their trips
    lines.sort_by_key(|(timestamp, _)| *timestamp);

    let mut file = File::create("data/berlinmod_instants.csv").unwrap();
    writeln!(file, "tripid,vehid,day,seqno,geom,t").unwrap();
    for (_, line) in &lines {
        writeln!(file, "{line}").unwrap();
    }
    println!("{records} trip records read from file 'berlinmod_trips.csv'.");
    println!(
        "{} observation records written in file 'berlinmod_instants.csv'.",
        lines.len()
    );
    print_elapsed(start);
}

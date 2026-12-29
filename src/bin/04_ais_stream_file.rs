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

//! Port of `meos/examples/04_ais_stream_file.c`: the AIS records of data/ais_instants.csv are
//! appended to one expandable sequence per ship, sent to the file `data/ais_trips_new.csv` each
//! time it holds 1000 instants and restarted with its last two.
//! #stream_ais of `common` holds the sequences and states when one is sent.

use std::{fs::File, io::Write as _};

use common::{stream_ais, BATCH_INSTANTS};

fn main() {
    let mut file = File::create("data/ais_trips_new.csv").unwrap();
    println!("Accumulating {BATCH_INSTANTS} instants before sending them to the output file");
    println!("(one '*' marker every output file update)");
    let (records, nulls, writes) = stream_ais(|mmsi, trip| {
        writeln!(file, "{mmsi}, {trip}").unwrap();
    });
    println!("\n{records} records read\n{nulls} incomplete records ignored");
    println!("{writes} writes to the output file");
}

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

//! Port of `meos/examples/02_ais_read.c`: the AIS records of data/ais_instants.csv are read, and
//! the location and the speed over ground (SOG) of one out of 1000 are printed as temporal
//! instants. #read_ais of `common` reads the records.

use common::read_ais;
use meos::{TFloat, TGeoTrait as _, TGeogPoint};

fn main() {
    let (records, nulls) = read_ais(|n, record| {
        if n % 1000 == 0 {
            let location: TGeogPoint = record.location().parse().unwrap();
            let sog: TFloat = record.speed().parse().unwrap();
            println!(
                "MMSI: {}, Location: {} SOG : {sog:.2}",
                record.mmsi,
                location.as_wkt(2)
            );
        }
    });
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");
}

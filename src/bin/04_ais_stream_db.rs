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

//! Port of `meos/examples/04_ais_stream_db.c`: the AIS records of data/ais_instants.csv are
//! appended to one expandable sequence per ship, sent to a `MobilityDB` database each time it
//! holds 1000 instants and restarted with its last two. The argument is the connection string of
//! a database with the `MobilityDB` extension.
//! #stream_ais of `common` holds the sequences and states when one is sent.

use std::{env, time::Instant};

use common::{print_elapsed, stream_ais, BATCH_INSTANTS};
use postgres::{Client, NoTls};

fn main() {
    let start = Instant::now();
    let conninfo = env::args()
        .nth(1)
        .unwrap_or_else(|| "host=localhost user=postgres dbname=test".to_owned());
    let mut client = Client::connect(&conninfo, NoTls).unwrap();
    // Only the names of the system catalog are read without their schema
    client
        .batch_execute("SELECT pg_catalog.set_config('search_path', '', false)")
        .unwrap();

    println!("Creating the table AISTrips in the database");
    client
        .batch_execute(
            "DROP TABLE IF EXISTS public.AISTrips;
             CREATE TABLE public.AISTrips(MMSI integer PRIMARY KEY, trip public.tgeogpoint);",
        )
        .unwrap();

    println!("Accumulating {BATCH_INSTANTS} instants before sending them to the database");
    println!("(one '*' marker every database update)");
    let (records, nulls, writes) = stream_ais(|mmsi, trip| {
        // The text MEOS writes for the trip holds no quote
        client
            .batch_execute(&format!(
                "INSERT INTO public.AISTrips(MMSI, trip) VALUES ({mmsi}, '{trip}')
                 ON CONFLICT (MMSI) DO UPDATE
                 SET trip = public.update(AISTrips.trip, EXCLUDED.trip, true);"
            ))
            .unwrap();
    });
    println!("\n{records} records read\n{nulls} incomplete records ignored");
    println!("{writes} writes to the database");

    let query = "SELECT MMSI, public.numInstants(trip) FROM public.AISTrips;";
    println!("Result of the query '{query}'\n");
    println!("   mmsi    | numinstants");
    println!("-----------+-------------");
    for row in client.query(query, &[]).unwrap() {
        let (mmsi, instants): (i32, i32) = (row.get(0), row.get(1));
        println!(" {mmsi} |     {instants}");
    }
    print_elapsed(start);
}

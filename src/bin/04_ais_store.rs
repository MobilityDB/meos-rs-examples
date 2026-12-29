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

//! Port of `meos/examples/04_ais_store.c`: the AIS records of data/ais_instants.csv are stored in
//! a `MobilityDB` database, one row per record holding its location and its speed over ground
//! (SOG) as temporal instants. The argument is the connection string of a database with the
//! `MobilityDB` extension.
//! #read_ais of `common` reads the records.

use std::{env, time::Instant};

use common::{print_elapsed, read_ais};
use meos::{TFloat, TGeoTrait as _, TGeogPoint};
use postgres::{Client, NoTls, Transaction};

/// The number of instants of which one prints a `*`.
const BATCH_INSTANTS: usize = 10000;
/// The number of records stored by one INSERT.
const BULK_INSERT: usize = 20;

/// Stores the rows and empties them.
fn insert(transaction: &mut Transaction, rows: &mut Vec<String>) {
    let sql = format!(
        "INSERT INTO public.AISInstants(MMSI, location, SOG) VALUES {};",
        rows.join(", ")
    );
    transaction.batch_execute(&sql).unwrap();
    rows.clear();
}

fn main() {
    let start = Instant::now();
    let conninfo = env::args()
        .nth(1)
        .unwrap_or_else(|| "host=localhost user=postgres dbname=test".to_owned());
    let mut client = Client::connect(&conninfo, NoTls).unwrap();
    // One transaction holds the whole program, and only the names of the system catalog are
    // read without their schema
    let mut transaction = client.transaction().unwrap();
    transaction
        .batch_execute("SELECT pg_catalog.set_config('search_path', '', false)")
        .unwrap();

    println!("Creating the table in the database");
    transaction
        .batch_execute(
            "DROP TABLE IF EXISTS public.AISInstants;
             CREATE TABLE public.AISInstants(MMSI integer, location public.tgeogpoint, SOG public.tfloat);",
        )
        .unwrap();

    println!("Reading the instants (one '*' marker every {BATCH_INSTANTS} instants)");
    let mut rows = Vec::with_capacity(BULK_INSERT);
    let (records, nulls) = read_ais(|n, record| {
        if n % BATCH_INSTANTS == 0 {
            print!("*");
        }
        let location: TGeogPoint = record.location().parse().unwrap();
        let sog: TFloat = record.speed().parse().unwrap();
        // The text MEOS writes for the values holds no quote
        rows.push(format!(
            "({}, '{}', '{sog}')",
            record.mmsi,
            location.as_ewkt(15)
        ));
        if rows.len() == BULK_INSERT {
            insert(&mut transaction, &mut rows);
        }
    });
    if !rows.is_empty() {
        insert(&mut transaction, &mut rows);
    }
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");

    let query = "SELECT COUNT(*) FROM public.AISInstants";
    let count: i64 = transaction.query_one(query, &[]).unwrap().get(0);
    transaction.commit().unwrap();
    println!("Query '{query}' returned {count}");
    print_elapsed(start);
}

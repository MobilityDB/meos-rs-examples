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

//! Port of `meos/examples/09_berlinmod_aggregate.c`: the extent of the trips of
//! data/berlinmod_trips.csv and their temporal count by hour. The crate has no aggregate, so the
//! program calls the transition and final functions of `meos::sys`.
//! #read_trips of `common` reads the trips.

use std::{ptr::null_mut, time::Instant};

use chrono::{TimeDelta, TimeZone as _, Utc};
use common::{print_elapsed, read_trips};
use meos::{sys, STBox, TInt, Temporal as _};

fn main() {
    let start = Instant::now();
    let origin = Utc.with_ymd_and_hms(2020, 6, 1, 0, 0, 0).unwrap();
    // The states of the two aggregates, each made by the first call of its transition function
    let mut extent: *mut sys::STBox = null_mut();
    let mut count: *mut sys::SkipList = null_mut();
    let (records, _) = read_trips(|_, trip| {
        let hours = trip.time().tprecision(TimeDelta::hours(1), origin, "UTC");
        unsafe {
            extent = sys::tspatial_extent_transfn(extent, trip.inner());
            count = sys::tstzspanset_tcount_transfn(count, hours.inner());
        }
    });
    println!("\n{records} trip records read\n");

    // The box and the count own the results of the aggregates
    let extent = STBox::from_inner(extent);
    println!("Extent\n------\n\n{}\n", extent.as_ewkt(6));
    let count = TInt::from_inner_as_temporal(unsafe { sys::temporal_tagg_finalfn(count) });
    println!("Temporal count\n--------------\n");
    for sequence in count.sequences() {
        println!("{sequence}");
    }
    print_elapsed(start);
}

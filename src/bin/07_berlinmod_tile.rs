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

//! Port of `meos/examples/07_berlinmod_tile.c`: the trips of data/berlinmod_trips.csv are split
//! by spatial tiles of 5 km and their speed by tiles of 10 m/s and one day, and the count, the
//! duration and the distance of each tile are printed.
//! #read_trips of `common` reads the trips.

use std::{ptr::addr_of_mut, time::Instant};

use chrono::{TimeDelta, TimeZone as _, Utc};
use common::{print_elapsed, read_trips, text};
use geos::Geometry;
use meos::{sys, STBox, TBox, TGeoTrait as _, Temporal as _};

static NO_TIME: sys::Interval = sys::Interval {
    time: 0,
    day: 0,
    month: 0,
};

/// The count, the duration and, for a trip, the distance in km in a tile. The duration is the
/// interval of `PostgreSQL`, whose text states days and hours apart, as the C program prints it.
#[derive(Clone)]
struct Total {
    count: usize,
    duration: sys::Interval,
    distance: f64,
}

impl Total {
    const EMPTY: Total = Total {
        count: 0,
        duration: sys::Interval {
            time: 0,
            day: 0,
            month: 0,
        },
        distance: 0.0,
    };

    /// Counts a part of a trip or of a speed and adds its duration.
    fn add(&mut self, part: *const sys::Temporal) {
        self.count += 1;
        unsafe {
            let duration = sys::temporal_duration(part, false);
            let sum = sys::add_interval_interval(duration, &raw const self.duration);
            self.duration = sum.read();
            sys::meos_free(duration.cast());
            sys::meos_free(sum.cast());
        }
    }

    fn duration(&self) -> String {
        let mut size = 0;
        unsafe {
            text(sys::interval_out(
                &raw const self.duration,
                addr_of_mut!(size),
            ))
        }
    }
}

fn main() {
    let start = Instant::now();
    // The spatial tiles of the trips
    let extent: STBox =
        "SRID=3857;STBOX X((473212.810151,6578740.528027),(499152.544688,6607165.513683))"
            .parse()
            .unwrap();
    let mut origin = Geometry::new_from_wkt("Point(0 0)").unwrap();
    origin.set_srid(3857);
    let trip_tiles = extent.space_tiles(5e3, 5e3, 0.0, &origin, true);
    // The value and time tiles of the speed of the trips
    let extent: TBox = "TBox XT([0, 35),[2020-06-01, 2020-06-05))".parse().unwrap();
    let first_day = Utc.with_ymd_and_hms(2020, 6, 1, 0, 0, 0).unwrap();
    let speed_tiles = extent.value_time_tiles_float(10.0, TimeDelta::days(1), 0.0, first_day, true, "UTC");

    let mut trip_totals = vec![Total::EMPTY; trip_tiles.len()];
    let mut speed_totals = vec![Total::EMPTY; speed_tiles.len()];
    println!("Processing records (one marker per trip)");
    let (records, nulls) = read_trips(|_, trip| {
        print!("*");
        for (tile, total) in trip_tiles.iter().zip(&mut trip_totals) {
            if let Some(part) = trip.at_stbox(tile, false) {
                total.add(part.inner());
                total.distance += part.length() / 1e3;
            }
        }
        let speed = trip.speed();
        for (tile, total) in speed_tiles.iter().zip(&mut speed_totals) {
            if let Some(part) = speed.at_tbox(tile) {
                total.add(part.inner());
            }
        }
    });
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");

    println!("-------------\n Trip tiles\n-------------");
    for (i, (tile, total)) in trip_tiles.iter().zip(&trip_totals).enumerate() {
        if unsafe { sys::interval_cmp(&raw const total.duration, &raw const NO_TIME) } != 0 {
            println!(
                "Tile: {i}, Box: {}, Count: {}, Duration: {}, Distance: {:.6}",
                tile.as_ewkt(0),
                total.count,
                total.duration(),
                total.distance
            );
        }
    }
    println!("\n-------------\n Speed tiles\n-------------");
    for (i, (tile, total)) in speed_tiles.iter().zip(&speed_totals).enumerate() {
        println!(
            "Tile: {i}, Span: {}, Period: {}, Count: {}, Duration: {}",
            tile.to_floatspan().as_text(0),
            tile.to_tstzspan().as_text(),
            total.count,
            total.duration()
        );
    }
    print_elapsed(start);
}

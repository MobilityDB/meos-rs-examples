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

//! Port of `meos/examples/floatspanset_agg.c`: the float span sets of data/floatspanset.csv are
//! united in ten groups.
//! #read_csv of `common` reads the records.

use std::time::Instant;

use common::{print_elapsed, read_csv};
use meos::FloatSpanSet;

const NUM_GROUPS: usize = 10;

fn main() {
    let start = Instant::now();
    let mut groups: [Option<FloatSpanSet>; NUM_GROUPS] = Default::default();
    let (records, nulls) = read_csv("data/floatspanset.csv", 2, |_, record| {
        let k: usize = record[0].parse().unwrap();
        let spanset: FloatSpanSet = record[1].parse().unwrap();
        println!("k: {k}, spanset: {}", spanset.as_text(3));
        let group = &mut groups[k % NUM_GROUPS];
        *group = match group.take() {
            Some(union) => union.union(&spanset),
            None => Some(spanset),
        };
    });
    println!("\n{records} records read.\n{nulls} incomplete records ignored.");

    for (i, group) in groups.iter().enumerate() {
        println!("----------\nGroup: {}\n----------", i + 1);
        if let Some(union) = group {
            println!("spanset: {}", union.as_text(3));
        }
    }
    print_elapsed(start);
}

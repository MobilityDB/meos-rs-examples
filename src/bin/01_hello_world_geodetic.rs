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

//! Port of `meos/examples/01_hello_world_geodetic.c`: each temporal geography point is read from
//! its WKT and printed as its WKT and its MF-JSON, which names the reference system EPSG:4326.
//! #mfjson of `common` writes the MF-JSON.

use common::mfjson;
use meos::TGeogPoint;

fn main() {
    let values = [
        ("Temporal Instant", "POINT(1 1)@2000-01-01"),
        (
            "Temporal Sequence with Discrete Interpolation",
            "{POINT(1 1)@2000-01-01, POINT(2 2)@2000-01-02}",
        ),
        (
            "Temporal Sequence with Linear Interpolation",
            "[POINT(1 1)@2000-01-01, POINT(2 2)@2000-01-02]",
        ),
        (
            "Temporal Sequence with Step Interpolation",
            "Interp=Step;[POINT(1 1)@2000-01-01, POINT(2 2)@2000-01-02]",
        ),
        (
            "Temporal Sequence Set with Linear Interpolation",
            "{[POINT(1 1)@2000-01-01, POINT(2 2)@2000-01-02],\
             [POINT(3 3)@2000-01-03, POINT(3 3)@2000-01-04]}",
        ),
        (
            "Temporal Sequence Set with Step Interpolation",
            "Interp=Step;{[POINT(1 1)@2000-01-01, POINT(2 2)@2000-01-02],\
             [POINT(3 3)@2000-01-03, POINT(3 3)@2000-01-04]}",
        ),
    ];
    for (i, (title, wkt)) in values.into_iter().enumerate() {
        let point: TGeogPoint = wkt.parse().unwrap();
        // The C program rules a title with Step interpolation one character shorter, and
        // follows the title of the instant with an empty line
        let rule = "-".repeat(title.len() + if title.contains("Step") { 3 } else { 4 });
        let after = if i == 0 { "\n" } else { "" };
        println!(
            "\n{rule}\n| {title} |\n{rule}\n{after}WKT:\n----\n{wkt}\n\nMF-JSON:\n--------\n{}",
            mfjson(&point, Some("EPSG:4326"))
        );
    }
}

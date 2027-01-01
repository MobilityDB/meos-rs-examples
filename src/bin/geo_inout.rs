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

//! Port of `meos/examples/geo_inout.c`: geometries are written as WKT, `GeoJSON` and `HexEWKB` and
//! read back.

use meos::{meos_initialize, Geometry, WKBVariant};

/// Prints an error when the geometry read back from a format is not the one written.
fn check(geo: &Geometry, back: &Geometry, format: &str, wkt: &str, written: &str) {
    if geo != back {
        println!("ERROR: Distinct input and output geometries in {format}\n{wkt}\n{written}");
    }
}

fn main() {
    meos_initialize();
    for (title, wkt) in [
        ("Point", "POINT(1 1)"),
        ("Linestring", "Linestring(1 1,2 2,1 1)"),
        ("Polygon", "Polygon((1 1,1 2,2 2,2 1,1 1))"),
    ] {
        // The geometry is in SRID 4326, the one a GeoJSON geometry is in
        let geo = Geometry::from_text(wkt, 4326).unwrap();

        // WKT does not state the SRID
        let as_text = geo.as_text(6);
        let back = Geometry::from_text(&as_text, 4326).unwrap();
        check(&geo, &back, "WKT", wkt, &as_text);

        let geojson = geo.as_geo_json(1, 6, None);
        let back = Geometry::from_geo_json(&geojson).unwrap();
        check(&geo, &back, "GeoJSON", wkt, &geojson);

        let hexwkb = geo.as_hexewkb(WKBVariant::XDR);
        let back = Geometry::from_hexewkb(&hexwkb).unwrap();
        check(&geo, &back, "HexEWKB", wkt, &hexwkb);

        // The C program rules a title one character shorter
        let rule = "-".repeat(title.len() + 3);
        println!("\n{rule}\n| {title} |\n{rule}\n\nWKT:\n----\n{wkt}\n\nText:\n-----\n{as_text}\n");
        println!("GeoJSON:\n--------\n{geojson}\nHexWKB:\n-------\n{hexwkb}");
    }
}

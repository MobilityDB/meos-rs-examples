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
//! read back. The geometries of the crate are those of the `geos` crate, so the program reads and
//! writes the ones of MEOS with the functions of `meos::sys`.
//! `Geo` frees its geometry as #Owned of the crate does.

use std::{
    ffi::CString,
    ptr::{addr_of_mut, null},
};

use common::text;
use meos::{meos_initialize, sys};

/// A geometry of MEOS, freed when dropped.
struct Geo(*mut sys::GSERIALIZED);

impl Drop for Geo {
    fn drop(&mut self) {
        unsafe { sys::meos_free(self.0.cast()) };
    }
}

/// Reads a geometry with `read`, a function of MEOS that reads a text.
fn read(string: &str, read: impl FnOnce(*const std::ffi::c_char) -> *mut sys::GSERIALIZED) -> Geo {
    let string = CString::new(string).unwrap();
    let geo = read(string.as_ptr());
    assert!(!geo.is_null(), "MEOS reads no geometry");
    Geo(geo)
}

/// Prints an error when the geometry read back from a format is not the one written.
fn check(geo: &Geo, back: &Geo, format: &str, wkt: &str, written: &str) {
    if !unsafe { sys::geo_same(geo.0, back.0) } {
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
        let mut size = 0;
        let size = addr_of_mut!(size);
        // The geometry is in SRID 4326, the one a GeoJSON geometry is in
        let geo = read(wkt, |s| unsafe { sys::geo_from_text(s, 4326) });

        // WKT does not state the SRID
        let as_text = unsafe { text(sys::geo_as_text(geo.0, 6, size)) };
        let back = read(&as_text, |s| unsafe { sys::geo_from_text(s, 4326) });
        check(&geo, &back, "WKT", wkt, &as_text);

        let geojson = unsafe { text(sys::geo_as_geojson(geo.0, 1, 6, null(), size)) };
        let back = read(&geojson, |s| unsafe { sys::geo_from_geojson(s) });
        check(&geo, &back, "GeoJSON", wkt, &geojson);

        let hexwkb = unsafe { text(sys::geo_as_hexewkb(geo.0, sys::WKB_XDR as u8, size)) };
        let back = read(&hexwkb, |s| unsafe { sys::geom_from_hexewkb(s) });
        check(&geo, &back, "HexEWKB", wkt, &hexwkb);

        // The C program rules a title one character shorter
        let rule = "-".repeat(title.len() + 3);
        println!("\n{rule}\n| {title} |\n{rule}\n\nWKT:\n----\n{wkt}\n\nText:\n-----\n{as_text}\n");
        println!("GeoJSON:\n--------\n{geojson}\nHexWKB:\n-------\n{hexwkb}");
    }
}

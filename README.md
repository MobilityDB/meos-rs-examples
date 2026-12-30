# meos-rs examples

Rust ports, on [meos-rs](https://github.com/MobilityDB/meos-rs), of the C programs in
[meos/examples](https://github.com/MobilityDB/MobilityDB/tree/master/meos/examples) of MobilityDB,
which the [tutorial programs of MEOS](https://www.libmeos.org/tutorialprograms/) explain. Each
file of `src/bin` has the name of its C program, and its program prints and writes the same output:

| Program | What it does |
|---|---|
| [01_hello_world](./src/bin/01_hello_world.rs), [01_hello_world_geodetic](./src/bin/01_hello_world_geodetic.rs) | Prints temporal points as WKT and MF-JSON |
| [02_ais_read](./src/bin/02_ais_read.rs) | Reads AIS records from a CSV file |
| [03_ais_assemble](./src/bin/03_ais_assemble.rs), [03_berlinmod_assemble](./src/bin/03_berlinmod_assemble.rs) | Assembles instants into trips |
| [04_ais_store](./src/bin/04_ais_store.rs) | Stores AIS records in a MobilityDB database |
| [04_ais_stream_db](./src/bin/04_ais_stream_db.rs), [04_ais_stream_file](./src/bin/04_ais_stream_file.rs) | Streams AIS records to a database or a file through expandable sequences |
| [05_berlinmod_disassemble](./src/bin/05_berlinmod_disassemble.rs) | Disassembles trips into instants |
| [06_berlinmod_clip](./src/bin/06_berlinmod_clip.rs) | Clips trips to the communes of Brussels |
| [07_berlinmod_tile](./src/bin/07_berlinmod_tile.rs) | Splits trips and their speed by tiles |
| [08_berlinmod_simplify](./src/bin/08_berlinmod_simplify.rs) | Simplifies trips |
| [09_berlinmod_aggregate](./src/bin/09_berlinmod_aggregate.rs) | Computes the extent and the temporal count of trips |
| [ais_transform](./src/bin/ais_transform.rs), [floatspanset_agg](./src/bin/floatspanset_agg.rs), [geo_inout](./src/bin/geo_inout.rs) | Transforms coordinates, aggregates span sets, reads and writes geometries |

The library `src/lib.rs` holds what several programs share: the readers of the AIS and BerlinMOD
files and the expandable sequences. The programs use the object layer of meos-rs, and call
`meos::sys` where the crate has no equivalent.

## Running a program

The programs use the GEOS library, a clone of meos-rs beside the one of this repository, and MEOS built with every type family from the master branch of MobilityDB, which `pkg-config` finds
under the name `meos`:

```shell
git clone https://github.com/MobilityDB/MobilityDB.git
cmake -S MobilityDB -B MobilityDB/build -DMEOS=on -DALL=on
cmake --build MobilityDB/build --parallel
sudo cmake --install MobilityDB/build
```

They read the data of MobilityDB, so they run from its folder `meos/examples`:

```shell
git clone https://github.com/MobilityDB/meos-rs.git
git -C meos-rs fetch origin pull/32/head
git -C meos-rs checkout FETCH_HEAD
git clone https://github.com/MobilityDB/meos-rs-examples.git
cd meos-rs-examples
cargo build
cd ../MobilityDB/meos/examples
../../../meos-rs-examples/target/debug/02_ais_read
```

The clone of meos-rs is at its pull request [32](https://github.com/MobilityDB/meos-rs/pull/32),
which holds the object layer the programs use. It needs no submodule, since the programs link the
installed MEOS.

`04_ais_store` and `04_ais_stream_db` store their data in a database with the MobilityDB
extension, whose connection string is their argument, such as
`"host=localhost user=postgres dbname=test"`. They create the tables `AISInstants`
and `AISTrips` again.

## Notebooks

| Notebook | What it does |
|---|---|
| [Getting started](./notebooks/01-getting-started.ipynb) | Reads a moving point, computes its length and its speed, moves it in time and clips it to a polygon |
| [The trips of ships](./notebooks/02-ais.ipynb) | Assembles AIS records into trips, draws them and stores them in a MobilityDB database |
| [The trips of cars in Brussels](./notebooks/03-berlinmod.ipynb) | Draws BerlinMOD trips, clips them to the communes, simplifies them, counts them by the hour and splits them into tiles |

They run in Jupyter on the kernel [evcxr](https://github.com/evcxr/evcxr), with the libraries of the
programs, and read the data of a clone of MobilityDB beside this repository, or in the folder that the
environment variable `MEOS_EXAMPLES` names. The kernel finds the standard library of Rust through
`LD_LIBRARY_PATH`:

```shell
cargo install evcxr_jupyter --version 0.23.0 --locked
evcxr_jupyter --install
export LD_LIBRARY_PATH="$(rustc --print target-libdir):$LD_LIBRARY_PATH"
jupyter lab notebooks
```

## Comparing the programs with their C programs

`tools/compare_examples.py` runs each C program and its Rust port and fails when their output
differs. The CI runs it on every pull request and every day, over the master branch of MobilityDB
and the object layer of meos-rs, and runs under valgrind the programs that need no database:

```shell
python3 tools/compare_examples.py --conninfo "<connection string>" ../MobilityDB
```

## License

The programs are provided under the [PostgreSQL License](./LICENSE).

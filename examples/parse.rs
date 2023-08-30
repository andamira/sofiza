//! This is a simple example that loads an sfz instrument,
//! and prints the parsed result
//!

use sofiza::Instrument;
use std::{env, path::Path};

fn main() {
    let filepath = Path::new(concat![
        env!("CARGO_MANIFEST_DIR"),
        "/examples/instruments/Nylon Guitar.sfz"
    ]);

    let i = Instrument::from_file(filepath).expect("Couldn't parse the instrument.");

    // for region in &i.regions {
    //     println!("{:?}", region);
    // }

    println!("{:#?}", i);

    println!("groups: {}\nregions: {}", i.groups(), i.regions());
}

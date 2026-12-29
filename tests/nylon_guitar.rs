//
//!
//

use sofiza::{Instrument, Opcode};
use std::path::Path;

#[test]
fn nylon_guitar() {
    let source = include_str!("../examples/instruments/Nylon Guitar.sfz");
    let instrument = Instrument::from_sfz(source, Path::new("")).unwrap();

    assert_eq!(instrument.groups(), 1);
    assert_eq!(instrument.regions(), 267);
    for region in &instrument.regions {
        assert_eq!(region.group(), Some(0));
        assert!(matches!(region.opcodes.get("sample"), Some(Opcode::sample(_))));
    }
}

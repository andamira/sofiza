//
//! Exercise the public parser independently of the lexer implementation.
//! Ignored cases assert the intended result. Remove each ignore when it passes.
//

use crate::{Instrument, Opcode, Region};
use std::path::Path;

fn region(body: &str) -> Region {
    let source = format!("<group>\r\n<region> {body}");
    let mut instrument = Instrument::from_sfz(&source, Path::new("")).unwrap();
    assert_eq!(instrument.regions.len(), 1);
    instrument.regions.pop().unwrap()
}

#[test]
fn assignments_survive_tabs_and_crlf() {
    let r = region("lokey=C4\thikey=72\r\nvolume=1.155\r\n");
    assert_eq!(r.opcodes.get("lokey"), Some(&Opcode::lokey(60)));
    assert_eq!(r.opcodes.get("hikey"), Some(&Opcode::hikey(72)));
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(1.155)));
}

#[test]
fn sample_preserves_spaces_unicode_equals_and_dots() {
    let r = region("sample=Viola suave ñ=2.take.01.wav lovel=12");
    let sample = Opcode::sample("Viola suave ñ=2.take.01.wav".into());
    assert_eq!(r.opcodes.get("sample"), Some(&sample));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
}

#[test]
#[ignore = "the lexer drops assignments with a leading minus"]
fn negative_volume() {
    let r = region("volume=-1.155");
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(-1.155)));
}

#[test]
#[ignore = "the lexer skips the slashes but reads the comment body"]
fn commented_assignment() {
    let r = region("\n// volume=3\nlovel=12");
    assert!(!r.opcodes.contains_key("volume"));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
}

#[test]
#[ignore = "an inline comment can override an active assignment"]
fn inline_comment_ends_at_crlf() {
    let r = region("volume=1 // volume=3\r\nhivel=99");
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(1.0)));
    assert_eq!(r.opcodes.get("hivel"), Some(&Opcode::hivel(99)));
}

#[test]
#[ignore = "the lexer passes only C to the note parser, which panics"]
fn sharp_note() {
    let r = region("lokey=C#4");
    assert_eq!(r.opcodes.get("lokey"), Some(&Opcode::lokey(61)));
}

#[test]
#[ignore = "the first dot makes the lexer stop at the next space"]
fn sample_with_space_after_dot() {
    let r = region("sample=Viola.v2 soft.wav lovel=12");
    let sample = Opcode::sample("Viola.v2 soft.wav".into());
    assert_eq!(r.opcodes.get("sample"), Some(&sample));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
}

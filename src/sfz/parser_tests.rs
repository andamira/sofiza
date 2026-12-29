//
//! Exercise the public parser independently of the lexer implementation.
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
fn negative_volume() {
    let r = region("volume=-1.155");
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(-1.155)));
}

#[test]
fn commented_assignment() {
    let r = region("\n// volume=3\nlovel=12");
    assert!(!r.opcodes.contains_key("volume"));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
}

#[test]
fn inline_comment_ends_at_crlf() {
    let r = region("volume=1 // volume=3\r\nhivel=99");
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(1.0)));
    assert_eq!(r.opcodes.get("hivel"), Some(&Opcode::hivel(99)));
}

#[test]
fn sharp_note() {
    let r = region("lokey=C#4");
    assert_eq!(r.opcodes.get("lokey"), Some(&Opcode::lokey(61)));
}

#[test]
fn sample_with_space_after_dot() {
    let r = region("sample=Viola.v2 soft.wav lovel=12");
    let sample = Opcode::sample("Viola.v2 soft.wav".into());
    assert_eq!(r.opcodes.get("sample"), Some(&sample));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
}

#[test]
fn signed_values_and_decimal_forms() {
    let r = region("volume=-1.25e+0 tune=-2 bend_up=+200 ampeg_attack=.5 ampeg_decay=1.");
    assert_eq!(r.opcodes.get("volume"), Some(&Opcode::volume(-1.25)));
    assert_eq!(r.opcodes.get("tune"), Some(&Opcode::tune(-2)));
    assert_eq!(r.opcodes.get("bend_up"), Some(&Opcode::bend_up(200)));
    assert_eq!(r.opcodes.get("ampeg_attack"), Some(&Opcode::ampeg_attack(0.5)));
    assert_eq!(r.opcodes.get("ampeg_decay"), Some(&Opcode::ampeg_decay(1.0)));
}

#[test]
fn malformed_values_leave_the_next_assignment_intact() {
    let r = region("volume=1e+ hikey=C#99 tune=-999 lovel=1.5 offset= pan=42");
    assert_eq!(r.opcodes.len(), 1);
    assert_eq!(r.opcodes.get("pan"), Some(&Opcode::pan(42.0)));
}

#[test]
fn path_ends_before_unknown_assignment_or_section() {
    let r = region("sample=two words.wav future_cc1=3 lovel=12");
    assert_eq!(r.opcodes.get("sample"), Some(&Opcode::sample("two words.wav".into())));
    assert_eq!(r.opcodes.get("lovel"), Some(&Opcode::lovel(12)));
    let i = Instrument::from_sfz("<region>sample=one.wav <region>sample=two.wav", Path::new(""))
        .unwrap();
    assert_eq!(i.regions.len(), 2);
    assert_eq!(i.regions[0].opcodes.get("sample"), Some(&Opcode::sample("one.wav".into())));
}

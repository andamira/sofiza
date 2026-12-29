//
//! Validate complete opcode values before converting them to their SFZ types.
//

use devela::TextScanner;
use regex::Regex;

pub(crate) fn check_f32_between(value: &str, min: f32, max: f32) -> Option<f32> {
    let mut s = TextScanner::new(value);
    // Keep the shorthand forms .5 and 1. accepted by the previous parser.
    // FromStr checks the complete spelling, including any exponent.
    if s.take_ascii_decimal().is_some() {
        if !s.is_eof() && s.rest() != b"." {
            return None;
        }
    } else if !value.strip_prefix(['+', '-']).unwrap_or(value).starts_with('.') {
        return None;
    }
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

pub(crate) fn check_u8_between(value: &str, min: u8, max: u8) -> Option<u8> {
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

pub(crate) fn check_i8_between(value: &str, min: i8, max: i8) -> Option<i8> {
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

pub(crate) fn check_i16_between(value: &str, min: i16, max: i16) -> Option<i16> {
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

pub(crate) fn check_u16_between(value: &str, min: u16, max: u16) -> Option<u16> {
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

pub(crate) fn check_u32_between(value: &str, min: u32, max: u32) -> Option<u32> {
    value.parse().ok().filter(|n| (min..=max).contains(n))
}

/// Receive a string, try to parse it as MIDI note (see "key" opcodes)
///
pub(crate) fn check_midi_note(value: &str) -> Option<u8> {
    static NOTE: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^([a-gA-G][bB#]?)(-?[0-9]+)$").unwrap());
    if let Some(captures) = NOTE.captures(value) {
        // encoded as text
        let note_semitones = match captures[1].to_lowercase().as_str() {
            "c" => 0,
            "c#" => 1,
            "db" => 1,
            "d" => 2,
            "d#" => 3,
            "eb" => 3,
            "e" => 4,
            "f" => 5,
            "f#" => 6,
            "gb" => 6,
            "g" => 7,
            "g#" => 8,
            "ab" => 8,
            "a" => 9,
            "a#" => 10,
            "bb" => 10,
            "b" => 11,
            _ => return None,
        };
        let octave = captures[2].parse::<i8>().ok()?;
        let note = 12 + note_semitones + i16::from(octave) * 12;
        u8::try_from(note).ok().filter(|&n| n <= 127)
    } else {
        // encoded as u8
        check_u8_between(value, 0, 127)
    }
}

/*
// IDEA:WIP create wrapper macro
// check!(value, f32, 0.1, 100.)
//
// https://stackoverflow.com/questions/34214136/how-do-i-match-the-type-of-an-expression-in-a-rust-macro
// problem: know what to return
//
#[macro_export]
macro_rules! check {
    ( $value:expr, f32, $min:expr, $max:expr  ) => {
        let num = utils::check_f32_between($value, $min, $max);
        num.and(Some(Opcode::pan(num.unwrap_or_default())))
    };
}
*/

// IDEA:WIP make helper (generic?) function for parsing numbers
//
// pub(crate) fn test_helper<T: FromStr + Debug>(value: &str) -> T {
//     print_type(value);
//     let num  = value.parse::<T>()
//         .expect(&format!("ERROR: `{}` is not a valid {:?} number", value,
//                 "T"));
//                 //core::any::type_name::<f32>));
//     num
// }

// impl<T> Debug for <T as FromStr>::Err {
// }

#[cfg(test)]
mod tests_parse {
    use super::check_midi_note;

    #[test]
    fn test_parse_valid_midi_notes() {
        assert_eq!(check_midi_note("0"), Some(0));
        assert_eq!(check_midi_note("125"), Some(125));
        assert_eq!(check_midi_note("C4"), Some(60));
        assert_eq!(check_midi_note("Bb7"), Some(106));
        assert_eq!(check_midi_note("g#0"), Some(20));
        assert_eq!(check_midi_note("c#-1"), Some(1));
    }

    #[test]
    fn test_parse_invalid_midi_notes() {
        assert_eq!(check_midi_note("128"), None);
        assert_eq!(check_midi_note("-1"), None);
        assert_eq!(check_midi_note("c"), None);
        assert_eq!(check_midi_note("de#2"), None);
        assert_eq!(check_midi_note("d#-9"), None);
        assert_eq!(check_midi_note("q#2"), None);
    }
}

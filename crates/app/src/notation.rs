//! Pitch spelling and staff positions for standard notation.
//! Guitars use a treble clef with an 8 below (written an octave above
//! sounding pitch); basses use a bass clef with an 8 below.

/// A written note: diatonic step (octave * 7 + letter, C = 0) and accidental.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spelled {
    pub step: i32,
    /// -1 flat, 0 natural, 1 sharp
    pub acc: i8,
}

/// Spell a MIDI note: sharps in sharp keys and C major, flats in flat keys.
pub fn spell(midi: i32, key: i8) -> Spelled {
    const SHARP: [(i32, i8); 12] = [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (3, 0), (3, 1), (4, 0), (4, 1), (5, 0), (5, 1), (6, 0)];
    const FLAT: [(i32, i8); 12] = [(0, 0), (1, -1), (1, 0), (2, -1), (2, 0), (3, 0), (4, -1), (4, 0), (5, -1), (5, 0), (6, -1), (6, 0)];
    let pc = midi.rem_euclid(12) as usize;
    let oct = midi.div_euclid(12) - 1;
    let (letter, acc) = if key < 0 { FLAT[pc] } else { SHARP[pc] };
    Spelled { step: oct * 7 + letter, acc }
}

/// Accidental the key signature gives a letter (0 = C … 6 = B).
pub fn key_acc(key: i8, letter: i32) -> i8 {
    const SHARPS: [i32; 7] = [3, 0, 4, 1, 5, 2, 6]; // F C G D A E B
    const FLATS: [i32; 7] = [6, 2, 5, 1, 4, 0, 3]; // B E A D G C F
    let n = key.unsigned_abs().min(7) as usize;
    if key > 0 && SHARPS[..n].contains(&letter) {
        1
    } else if key < 0 && FLATS[..n].contains(&letter) {
        -1
    } else {
        0
    }
}

/// Staff position in half line-gaps above the bottom line (0 = bottom line, 8 = top line).
pub fn staff_pos(step: i32, bass: bool) -> i32 {
    // Bottom line: treble E4 (4*7+2), bass G2 (2*7+4).
    step - if bass { 18 } else { 30 }
}

/// Positions of key-signature accidentals, in order.
pub fn key_positions(key: i8, bass: bool) -> Vec<i32> {
    const SHARP_POS: [i32; 7] = [8, 5, 9, 6, 3, 7, 4]; // F5 C5 G5 D5 A4 E5 B4
    const FLAT_POS: [i32; 7] = [4, 7, 3, 6, 2, 5, 1]; // B4 E5 A4 D5 G4 C5 F4
    let n = key.unsigned_abs().min(7) as usize;
    let off = if bass { -2 } else { 0 };
    let src = if key > 0 { &SHARP_POS } else { &FLAT_POS };
    src[..n].iter().map(|p| p + off).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_and_positions() {
        // Written E4 sits on the bottom line of the treble staff.
        assert_eq!(staff_pos(spell(64, 0).step, false), 0);
        // C#4 in a sharp key, Db4 in a flat key.
        assert_eq!(spell(61, 2), Spelled { step: 28, acc: 1 });
        assert_eq!(spell(61, -3), Spelled { step: 29, acc: -1 });
        // G major: F is sharp; F major: B is flat.
        assert_eq!((key_acc(1, 3), key_acc(1, 0)), (1, 0));
        assert_eq!(key_acc(-1, 6), -1);
        // Bass clef: G2 on the bottom line.
        assert_eq!(staff_pos(spell(43, 0).step, true), 0);
        assert_eq!(key_positions(2, false), vec![8, 5]);
        assert_eq!(key_positions(-1, true), vec![2]);
    }
}

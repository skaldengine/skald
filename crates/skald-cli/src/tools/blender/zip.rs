//! Ein Zip aus wenigen kleinen Texten, unverpackt. Mehr braucht die Erweiterung für Blender nicht.

/// Prüfsumme, wie Zip sie will (CRC-32)
fn crc(b: &[u8]) -> u32 {
    let step = |c: u32, _: i32| if c & 1 == 1 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
    !b.iter().fold(!0, |c, b| (0..8).fold(c ^ *b as u32, step))
}
/// Name mit `/` und Inhalt. Das Datum ist immer dasselbe, damit aus Gleichem Gleiches wird
pub fn zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut list): (Vec<u8>, Vec<u8>) = (vec![], vec![]);
    for (name, data) in files {
        let at = out.len() as u32;
        let size = data.len() as u32;
        // Fassung 2.0, Namen in UTF-8, unverpackt, 0 Uhr am 1. Januar 1980
        let mut same: Vec<u8> = [20u16, 0x0800, 0, 0, 33].iter().flat_map(|v| v.to_le_bytes()).collect();
        same.extend([crc(data), size, size].iter().flat_map(|v| v.to_le_bytes()));
        same.extend([name.len() as u16, 0].iter().flat_map(|v| v.to_le_bytes()));
        out.extend(b"PK\x03\x04");
        out.extend(&same);
        out.extend(name.as_bytes());
        out.extend(data);
        list.extend(b"PK\x01\x02\x14\x00");
        list.extend(&same);
        // Weder Bemerkung noch zweite Platte noch Rechte
        list.extend([0; 10]);
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (start, n) = (out.len() as u32, files.len() as u16);
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([n, n].iter().flat_map(|v| v.to_le_bytes()));
    out.extend([list.len() as u32, start].iter().flat_map(|v| v.to_le_bytes()));
    out.extend([0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_sum_is_the_usual_one() {
        assert_eq!((crc(b"123456789"), crc(b"")), (0xcbf4_3926, 0));
    }
    #[test]
    fn every_place_in_the_list_is_right() {
        let z = zip(&[("a.txt".into(), b"one".to_vec()), ("b/c.txt".into(), b"three".to_vec())]);
        let end = z.len() - 22;
        let u32_at = |i: usize| u32::from_le_bytes(z[i..i + 4].try_into().unwrap()) as usize;
        assert_eq!((&z[end..end + 4], z[end + 10]), (&b"PK\x05\x06"[..], 2));
        let (size, start) = (u32_at(end + 12), u32_at(end + 16));
        assert_eq!(start + size, end);
        // Der erste Eintrag der Liste hat 46 Byte und seinen Namen, dann kommt der zweite
        let second = start + 46 + 5;
        assert_eq!(&z[second..second + 4], b"PK\x01\x02");
        let at = u32_at(second + 42);
        assert_eq!((&z[at..at + 4], &z[at + 30..at + 42]), (&b"PK\x03\x04"[..], &b"b/c.txtthree"[..]));
    }
}

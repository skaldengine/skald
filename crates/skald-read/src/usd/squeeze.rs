//! Gepacktes in einer binären USD-Datei: LZ4 und Reihen ganzer Zahlen als Abstände.
use anyhow::{Context, Result, ensure};

const BROKEN: &str = "a packed part of the file is damaged. Download or export it again";

/// Eine Länge: Ab 15 folgen weitere Bytes, bis eines nicht voll ist
fn long(b: &[u8], at: &mut usize, half: u8) -> Result<usize> {
    let mut n = half as usize;
    if n == 15 {
        loop {
            let x = *b.get(*at).context(BROKEN)?;
            *at += 1;
            n += x as usize;
            if x != 255 {
                break;
            }
        }
    }
    Ok(n)
}
/// Ein Block LZ4. `most`: länger darf das Ergebnis nicht werden
fn block(b: &[u8], out: &mut Vec<u8>, most: usize) -> Result<()> {
    let start = out.len();
    let mut at = 0;
    while let Some(t) = b.get(at).copied() {
        at += 1;
        let n = long(b, &mut at, t >> 4)?;
        let own = b.get(at..at + n).context(BROKEN)?;
        ensure!(out.len() + n <= most, BROKEN);
        out.extend_from_slice(own);
        at += n;
        // Der letzte Abschnitt hat nur eigene Bytes
        if at == b.len() {
            break;
        }
        let back = b.get(at..at + 2).context(BROKEN)?;
        let back = u16::from_le_bytes([back[0], back[1]]) as usize;
        at += 2;
        let n = long(b, &mut at, t & 15)? + 4;
        ensure!(back > 0 && back <= out.len() - start && out.len() + n <= most, BROKEN);
        let from = out.len() - back;
        // Quelle und Ziel dürfen sich überlappen, dann wiederholt sich das Stück
        for k in 0..n {
            out.push(out[from + k]);
        }
    }
    Ok(())
}
/// Das erste Byte sagt, in wie viele Blöcke geteilt ist. 0 = einer ohne Länge davor
pub fn unpack(b: &[u8], most: usize) -> Result<Vec<u8>> {
    let (n, mut rest) = b.split_first().context(BROKEN)?;
    let mut out = vec![];
    if *n == 0 {
        block(rest, &mut out, most)?;
        return Ok(out);
    }
    for _ in 0..*n {
        let (len, next) = rest.split_first_chunk::<4>().context(BROKEN)?;
        let len = u32::from_le_bytes(*len) as usize;
        block(next.get(..len).context(BROKEN)?, &mut out, most)?;
        rest = &next[len..];
    }
    Ok(out)
}
/// `n` ganze Zahlen mit `size` Bytes (4 oder 8). Jede steht als Abstand zur vorigen da: der häufigste Abstand ohne
/// eigene Bytes, die anderen so kurz wie möglich
pub fn numbers(b: &[u8], n: usize, size: usize) -> Result<Vec<i64>> {
    let codes = (n * 2).div_ceil(8);
    let b = unpack(b, size + codes + n * size)?;
    let mut at = size + codes;
    ensure!(b.len() >= at, BROKEN);
    let read = |at: usize, len: usize| -> Result<i64> {
        let v = b.get(at..at + len).context(BROKEN)?;
        let mut x = [if v[len - 1] & 128 > 0 { 255u8 } else { 0 }; 8];
        x[..len].copy_from_slice(v);
        Ok(i64::from_le_bytes(x))
    };
    let usual = read(0, size)?;
    let (mut out, mut last) = (Vec::with_capacity(n), 0i64);
    for k in 0..n {
        let step = match (b[size + k / 4] >> (2 * (k % 4))) & 3 {
            0 => usual,
            c => {
                // Bei 4 Bytes sind es 1, 2 oder 4, bei 8 sind es 2, 4 oder 8
                let len = (size / 4) << (c - 1);
                at += len;
                read(at - len, len)?
            }
        };
        last = last.wrapping_add(step);
        if size == 4 {
            last = last as i32 as i64;
        }
        out.push(last);
    }
    Ok(out)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Packt, ohne etwas zu kürzen: ein Block nur aus eigenen Bytes
    pub fn pack(b: &[u8]) -> Vec<u8> {
        let mut o = vec![0];
        if b.len() < 15 {
            o.push((b.len() as u8) << 4);
        } else {
            o.push(15 << 4);
            let mut n = b.len() - 15;
            while n >= 255 {
                o.push(255);
                n -= 255;
            }
            o.push(n as u8);
        }
        o.extend(b);
        o
    }
    /// Jede Zahl mit vier Bytes, nur 0 als häufigster Abstand
    pub fn pack_numbers(v: &[i32]) -> Vec<u8> {
        let (mut codes, mut own, mut last) = (vec![0u8; (v.len() * 2).div_ceil(8)], vec![], 0i32);
        for (k, x) in v.iter().enumerate() {
            let d = x.wrapping_sub(last);
            last = *x;
            if d != 0 {
                codes[k / 4] |= 3 << (2 * (k % 4));
                own.extend(d.to_le_bytes());
            }
        }
        pack(&[vec![0; 4], codes, own].concat())
    }
    #[test]
    fn repeats_and_steps() {
        // Zwei eigene Bytes, dann acht aus den letzten zwei, dann ein letztes
        let twice = [0, 0x24, b'a', b'b', 2, 0, 0x10, b'!'];
        assert_eq!(unpack(&twice, 99).unwrap(), b"ababababab!");
        assert!(unpack(&twice, 9).is_err(), "longer than it may be");
        assert!(unpack(&[0, 0x24, b'a', b'b', 9, 0], 99).is_err(), "it points before the beginning");
        let v = [0, 0, 7, -3, 100_000, 100_000, i32::MIN, i32::MAX];
        let want: Vec<i64> = v.iter().map(|x| *x as i64).collect();
        assert_eq!(numbers(&pack_numbers(&v), v.len(), 4).unwrap(), want);
        assert_eq!(numbers(&pack_numbers(&[5; 300]), 300, 4).unwrap(), [5; 300]);
        assert!(numbers(&pack_numbers(&v), 80, 4).is_err());
        // Häufigster Abstand 1, einmal ein kurzer
        let b = [1, 0, 0, 0, 0b0001_0000, 250];
        assert_eq!(numbers(&pack(&b), 4, 4).unwrap(), [1, 2, -4, -3]);
    }
}

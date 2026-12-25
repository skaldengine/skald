const HEADER_WORDS: usize = 5;
const OP_CAPABILITY: u32 = 17;
const REFUSED: [(u32, &str); 2] = [
    (
        55,
        "It reads a storage image without stating its format, which older graphics cards cannot do. Declare the image \
         as WTexture2D and read it with rw_load().",
    ),
    (9, "It computes with 16 bit floats, which a GTX 1060 cannot do. Use float instead of half and float16_t."),
];

pub(super) fn refused(code: &[u8]) -> Option<&'static str> {
    let word = |i: usize| Some(u32::from_le_bytes(code.get(i * 4..i * 4 + 4)?.try_into().ok()?));
    let mut at = HEADER_WORDS;
    while let Some(first) = word(at).filter(|w| w & 0xffff == OP_CAPABILITY) {
        if let Some((_, why)) = REFUSED.iter().find(|r| Some(r.0) == word(at + 1)) {
            return Some(why);
        }
        at += (first >> 16).max(1) as usize;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(capabilities: &[u32]) -> Vec<u8> {
        let mut words = vec![0x0723_0203, 0x0001_0600, 0, 60, 0];
        words.extend(capabilities.iter().flat_map(|c| [2 << 16 | OP_CAPABILITY, *c]));
        words.extend([3 << 16 | 14, 0, 1]);
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    #[test]
    fn finds_the_capability_among_others() {
        assert!(refused(&module(&[1, 56, 55])).unwrap().contains("rw_load()"));
        assert!(refused(&module(&[1, 9, 56])).unwrap().contains("16 bit floats"));
        assert_eq!(refused(&module(&[1, 56])), None);
        assert_eq!(refused(&module(&[])), None);
        assert_eq!(refused(&[3, 2, 0x23, 7]), None);
    }
}

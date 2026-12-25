const HEADER_WORDS: usize = 5;
const OP_CAPABILITY: u32 = 17;
const STORAGE_IMAGE_READ_WITHOUT_FORMAT: u32 = 55;

pub(super) fn reads_without_format(code: &[u8]) -> bool {
    let word = |i: usize| Some(u32::from_le_bytes(code.get(i * 4..i * 4 + 4)?.try_into().ok()?));
    let mut at = HEADER_WORDS;
    while let Some(first) = word(at).filter(|w| w & 0xffff == OP_CAPABILITY) {
        if word(at + 1) == Some(STORAGE_IMAGE_READ_WITHOUT_FORMAT) {
            return true;
        }
        at += (first >> 16).max(1) as usize;
    }
    false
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
        assert!(reads_without_format(&module(&[1, 56, STORAGE_IMAGE_READ_WITHOUT_FORMAT])));
        assert!(!reads_without_format(&module(&[1, 56])));
        assert!(!reads_without_format(&module(&[])));
        assert!(!reads_without_format(&[3, 2, 0x23, 7]));
    }
}

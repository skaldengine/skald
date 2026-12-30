use super::*;
use crate::format::{HEAD, Head, Index, sum};

fn pack(block: u32, e: Entry) -> std::result::Result<Vec<u8>, String> {
    let data = b"0123456789";
    let index = serde_json::to_vec(&Index { block, entries: vec![e] }).unwrap();
    let index = zstd::bulk::compress(&index, 3).unwrap();
    let h = Head { offset: HEAD + data.len() as u64, len: index.len() as u64, sum: sum(&index) };
    let bytes = [&h.bytes()[..], data, &index].concat();
    let one = Pack::from_bytes("base.skp", Arc::new(Held { bytes, ..Default::default() }));
    let packs = one.and_then(|one| Packs::join(Path::new(""), vec![one])).map_err(|e| e.to_string())?;
    packs.read("a").map_err(|e| e.to_string())
}

#[test]
fn a_part_of_a_file_ends_with_the_file() {
    let f = folder("part").join("a");
    std::fs::write(&f, b"0123456789").unwrap();
    assert_eq!(read_range(&f, 4, 6).unwrap(), b"456789");
    assert!(read_range(&f, 10, 0).unwrap().is_empty());
    for (offset, len) in [(4, 7), (0, u32::MAX as usize), (0, usize::MAX), (11, 0), (u64::MAX, 1)] {
        let e = read_range(&f, offset, len).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::UnexpectedEof, "{offset} {len}");
        assert!(e.to_string().ends_with("has only 10 bytes"), "{e}");
    }
    assert_eq!(read_range(f.with_extension("no"), 0, 1).unwrap_err().kind(), ErrorKind::NotFound);
    std::fs::remove_dir_all(f.parent().unwrap()).unwrap();
}
#[test]
fn a_file_that_is_replaced_stays_whole_for_its_reader() {
    let d = folder("replaced");
    let [f, new] = ["a", "b"].map(|n| d.join(n));
    std::fs::write(&f, b"0123456789").unwrap();
    std::fs::write(&new, b"abc").unwrap();
    let open = open(&f).unwrap();
    assert_eq!(read_same(&f, b"012", 4, 2).unwrap().unwrap(), b"45");
    replace(&new, &f).unwrap();
    assert_eq!(open.part(&f, 4, 6).unwrap(), b"456789");
    assert!(read_same(&f, b"012", 0, 1).unwrap().is_none());
    assert!(read_same(&f, b"0123", 0, 1).unwrap().is_none(), "the new file is shorter than what is compared");
    assert_eq!(read_same(&f, b"ab", 2, 1).unwrap().unwrap(), b"c");
    assert_eq!(read_same(&new, b"a", 0, 1).unwrap_err().kind(), ErrorKind::NotFound);
    drop(open);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn a_pack_holds_all_that_its_list_names() {
    let good = || Entry {
        path: "a".into(),
        size: 10,
        offset: HEAD,
        blocks: vec![(10, sum(b"0123456789"))],
        ..Default::default()
    };
    assert_eq!(pack(BLOCK as u32, good()).unwrap(), b"0123456789");
    for (e, says) in [
        (Entry { blocks: vec![(u32::MAX, 0)], ..good() }, "cut off"),
        (Entry { offset: u64::MAX, ..good() }, "cut off"),
        (Entry { size: 1 << 40, ..good() }, "The rest of a is missing"),
    ] {
        let e = pack(BLOCK as u32, e).unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    for block in [0, u32::MAX] {
        assert!(pack(block, good()).unwrap_err().contains("wrong block size"), "{block}");
    }
}

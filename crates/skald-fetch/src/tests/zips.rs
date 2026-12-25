#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub data: Vec<u8>,
    pub mode: u32,
    pub claims: Option<u32>,
}

impl Item {
    pub fn new(name: &str, data: impl Into<Vec<u8>>) -> Self {
        Self { name: name.into(), data: data.into(), mode: 0o100_644, claims: None }
    }
    pub fn mode(mut self, mode: u32) -> Self {
        self.mode = mode;
        self
    }
    pub fn claims(mut self, size: u32) -> Self {
        self.claims = Some(size);
        self
    }
}

pub fn zip(items: &[Item]) -> Vec<u8> {
    let (mut out, mut list) = (vec![], vec![]);
    for item in items {
        let start = out.len() as u32;
        let packed = deflate(&item.data);
        let size = item.claims.unwrap_or(item.data.len() as u32);
        let mut head = vec![];
        put(&mut head, &[20, 0x0800, 8, 0, 0x21]);
        for number in [crc(&item.data), packed.len() as u32, size] {
            head.extend(number.to_le_bytes());
        }
        put(&mut head, &[item.name.len() as u16, 0]);
        out.extend(0x0403_4b50_u32.to_le_bytes());
        out.extend(&head);
        out.extend(item.name.as_bytes());
        out.extend(packed);
        list.extend(0x0201_4b50_u32.to_le_bytes());
        put(&mut list, &[3 << 8 | 20]);
        list.extend(&head);
        put(&mut list, &[0, 0, 0]);
        list.extend((item.mode << 16).to_le_bytes());
        list.extend(start.to_le_bytes());
        list.extend(item.name.as_bytes());
    }
    let start = out.len() as u32;
    let count = items.len() as u16;
    out.extend(&list);
    out.extend(0x0605_4b50_u32.to_le_bytes());
    put(&mut out, &[0, 0, count, count]);
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(start.to_le_bytes());
    put(&mut out, &[0]);
    out
}

fn put(to: &mut Vec<u8>, numbers: &[u16]) {
    numbers.iter().for_each(|n| to.extend(n.to_le_bytes()));
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    let mut parts = data.chunks(0xffff).peekable();
    if parts.peek().is_none() {
        return vec![1, 0, 0, 0xff, 0xff];
    }
    while let Some(part) = parts.next() {
        out.push(u8::from(parts.peek().is_none()));
        put(&mut out, &[part.len() as u16, !(part.len() as u16)]);
        out.extend(part);
    }
    out
}

fn crc(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = crc >> 1 ^ 0xedb8_8320 * (crc & 1);
        }
    }
    !crc
}

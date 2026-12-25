//! Eine geöffnete Datei: ihre Stücke und der Stand, den sie zuletzt auf der Platte hatte.
use crate::{
    ThingId,
    text::{Block, is_toml, pieces, sections},
};
use anyhow::Result;
use std::sync::Arc;

pub type Blocks = Vec<Arc<Block>>;

#[derive(Clone)]
pub struct File {
    pub blocks: Blocks,
    /// Zuletzt gelesen oder gespeichert, `None`: gibt es auf der Platte nicht
    pub disk: Option<Disk>,
}
#[derive(Clone)]
pub struct Disk {
    pub blocks: Blocks,
    pub text: Arc<str>,
    /// Zeilenenden wie unter Windows
    pub crlf: bool,
    pub bom: bool,
}
impl File {
    pub fn read(file: &str, raw: &str, next: impl FnMut() -> ThingId) -> Result<Self> {
        let d = Disk::read(file, raw, next)?;
        Ok(Self { blocks: d.blocks.clone(), disk: Some(d) })
    }
    pub fn empty(file: &str, root: ThingId) -> Self {
        let b = if is_toml(file) { Block::new(root, "", false, "") } else { Block::plain(root, "", "") };
        Self { blocks: vec![Arc::new(b)], disk: None }
    }
    pub fn position(&self, id: ThingId) -> Option<usize> {
        self.blocks.iter().position(|b| b.id == id && b.is_thing())
    }
    pub fn text(&self) -> String {
        text(&self.blocks)
    }
    pub fn dirty(&self) -> bool {
        match &self.disk {
            // Verglichen wird nur, was zwischen gleichen Stücken liegt: Danach wird in jedem Bild gefragt
            Some(d) => {
                let (a, b) = (&d.blocks[..], &self.blocks[..]);
                let at = a.iter().zip(b).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
                let (a, b) = (&a[at..], &b[at..]);
                let end = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| Arc::ptr_eq(a, b)).count();
                text(&a[..a.len() - end]) != text(&b[..b.len() - end])
            }
            None => true,
        }
    }
    /// Es gibt sie nicht mehr, nur auf der Platte vielleicht noch
    pub fn is_gone(&self) -> bool {
        self.blocks.is_empty()
    }
    /// Nichts mehr darin, nicht einmal ein Kommentar
    pub fn is_blank(&self) -> bool {
        self.blocks.iter().all(|b| b.to_text().trim().is_empty())
    }
}
impl Disk {
    pub fn read(file: &str, raw: &str, next: impl FnMut() -> ThingId) -> Result<Self> {
        let Form { text, crlf, bom } = Form::of(raw);
        let blocks = if is_toml(file) { pieces(&text, next)? } else { sections(file, &text, next) };
        let blocks = blocks.into_iter().map(Arc::new).collect();
        Ok(Self { blocks, text, crlf, bom })
    }
    pub fn written(&self, text: &str) -> String {
        let body = if self.crlf { text.replace("\r\n", "\n").replace('\n', "\r\n") } else { text.into() };
        if self.bom { format!("{BOM}{body}") } else { body }
    }
}
const BOM: char = '\u{feff}';
pub struct Form {
    pub text: Arc<str>,
    pub crlf: bool,
    pub bom: bool,
}
impl Form {
    pub fn of(raw: &str) -> Self {
        let body = raw.strip_prefix(BOM).unwrap_or(raw);
        let windows = body.matches("\r\n").count();
        let crlf = windows > 0 && windows == body.matches('\n').count();
        let text = if crlf { body.replace("\r\n", "\n").into() } else { body.into() };
        Self { text, crlf, bom: body.len() < raw.len() }
    }
}
pub fn text(b: &[Arc<Block>]) -> String {
    let mut t = String::new();
    b.iter().for_each(|b| b.push_text(&mut t));
    t
}
pub fn same(a: &Blocks, b: &Blocks) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b))
}

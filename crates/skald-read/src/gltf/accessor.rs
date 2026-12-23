//! Zahlenfelder (`accessor`) aus den Puffern lesen: Abstände, Zahlenarten, dünn besetzte Werte.
use super::{Doc, index};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

/// Wie die Zahlen eines Felds abgelegt sind
#[derive(Clone, Copy)]
struct Layout {
    /// Zahlenart nach glTF (`componentType`)
    kind: usize,
    /// Ganzzahlen als 0..1 oder −1..1 lesen
    norm: bool,
    count: usize,
    /// Zahlen je Eintrag
    width: usize,
}

impl Layout {
    fn size(&self, i: usize) -> Result<usize> {
        Ok(match self.kind {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            k => bail!("accessor {i}: component type {k} is not supported"),
        })
    }
    fn number(&self, b: &[u8]) -> f64 {
        let v = match self.kind {
            5120 => b[0] as i8 as f64,
            5121 => b[0] as f64,
            5122 => i16::from_le_bytes([b[0], b[1]]) as f64,
            5123 => u16::from_le_bytes([b[0], b[1]]) as f64,
            5125 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
            _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
        };
        match self.kind {
            5120 if self.norm => (v / 127.0).max(-1.0),
            5121 if self.norm => v / 255.0,
            5122 if self.norm => (v / 32767.0).max(-1.0),
            5123 if self.norm => v / 65535.0,
            _ => v,
        }
    }
}

impl Doc {
    /// Bytes eines Pufferabschnitts und sein Zeilenabstand
    pub(super) fn view(&self, i: usize) -> Result<(&[u8], Option<usize>)> {
        let v = self.at("bufferViews", i)?;
        Ok((self.bytes(v).with_context(|| format!("bufferView {i}"))?, index(&v["byteStride"])))
    }
    /// Das Stück eines Puffers, das `buffer`, `byteOffset` und `byteLength` nennen
    pub(super) fn bytes(&self, v: &Value) -> Result<&[u8]> {
        let i = index(&v["buffer"]).context("it names no buffer")?;
        let b = self.buffers.get(i).with_context(|| format!("buffer {i} is missing"))?;
        let (at, n) = (index(&v["byteOffset"]).unwrap_or(0), index(&v["byteLength"]).unwrap_or(0));
        b.get(at..at.saturating_add(n)).context("it lies outside the data")
    }

    /// Alle Zahlen eines Abschnitts. `source`: Objekt mit `bufferView` und `byteOffset`, `i`: für Meldungen
    fn numbers(&self, i: usize, source: &Value, l: Layout) -> Result<Vec<f64>> {
        let size = l.size(i)?;
        let (b, stride) = self.view(index(&source["bufferView"]).context("a bufferView is missing")?)?;
        let row = size * l.width;
        let (off, step) = (index(&source["byteOffset"]).unwrap_or(0), stride.filter(|s| *s > 0).unwrap_or(row));
        ensure!(step >= row, "accessor {i}: its entries overlap");
        let end = l.count.saturating_sub(1).saturating_mul(step).saturating_add(off).saturating_add(row);
        ensure!(l.count == 0 || end <= b.len(), "accessor {i} lies outside the data");
        if l.count == 0 {
            return Ok(vec![]);
        }
        let at = |k: usize| off + k / l.width * step + k % l.width * size;
        Ok((0..l.count * l.width).map(|k| l.number(&b[at(k)..])).collect())
    }

    /// Zahlenfeld als (Werte je Eintrag, Werte). Normalisierte Ganzzahlen werden zu 0..1 oder −1..1.
    pub fn read(&self, i: usize) -> Result<(usize, Vec<f64>)> {
        let a = self.at("accessors", i)?;
        let width = match a["type"].as_str().unwrap_or("") {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            t => bail!("accessor {i}: type '{t}' is not supported"),
        };
        let layout = Layout {
            kind: index(&a["componentType"]).unwrap_or(0),
            norm: a["normalized"].as_bool().unwrap_or(false),
            count: index(&a["count"]).unwrap_or(0),
            width,
        };
        let mut v = if a["bufferView"].is_null() {
            ensure!(layout.count < 1 << 24 && layout.count * width < 1 << 26, "accessor {i} is too large");
            vec![0.0; layout.count * width]
        } else {
            self.numbers(i, a, layout)?
        };
        if let Some(count) = index(&a["sparse"]["count"]) {
            self.fill_sparse(i, &a["sparse"], Layout { count, ..layout }, &mut v)?;
        }
        Ok((width, v))
    }

    /// Einzelne Einträge überschreiben: eine Liste von Stellen und eine von Werten
    fn fill_sparse(&self, i: usize, sparse: &Value, values: Layout, v: &mut [f64]) -> Result<()> {
        let places = &sparse["indices"];
        let kind = index(&places["componentType"]).unwrap_or(0);
        let at = self.numbers(i, places, Layout { kind, norm: false, count: values.count, width: 1 })?;
        let new = self.numbers(i, &sparse["values"], values)?;
        let n = values.width;
        for (at, new) in at.iter().zip(new.chunks_exact(n)) {
            let at = *at as usize * n;
            let to = v.get_mut(at..at + n).with_context(|| format!("accessor {i}: a sparse value lies outside"))?;
            to.copy_from_slice(new);
        }
        Ok(())
    }

    /// Zahlenfeld mit fester Breite
    pub fn vecs<const N: usize>(&self, i: usize) -> Result<Vec<[f32; N]>> {
        let (n, v) = self.read(i)?;
        ensure!(n == N, "accessor {i}: {n} values per entry instead of {N}");
        Ok(v.chunks_exact(N).map(|c| std::array::from_fn(|k| c[k] as f32)).collect())
    }
}

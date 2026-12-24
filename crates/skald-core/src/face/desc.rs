//! `faces/<name>.toml`: Ausdrücke, Eigenleben, Augen, Lippen und Falten eines Gesichts.
use super::controls::{Controls, Mix};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Was in der Datei steht. Fehlendes kommt aus `default.toml`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FaceDesc {
    /// Formen des Modells, die anders heißen: Regler → Formziele und wie stark
    #[serde(default)]
    pub shapes: BTreeMap<String, Shape>,
    pub life: LifeDesc,
    pub eyes: EyesDesc,
    pub speech: SpeechDesc,
    pub expressions: BTreeMap<String, ExprDesc>,
    pub folds: FoldDesc,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LifeDesc {
    pub blink: f32,
    pub saccades: f32,
    pub micro: f32,
    pub breath: f32,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct EyesDesc {
    pub bones: [String; 2],
    pub yaw: f32,
    pub up: f32,
    pub down: f32,
    pub head: f32,
    pub lids: f32,
}
pub type Shape = BTreeMap<String, f32>;
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SpeechDesc {
    pub strength: f32,
    pub stress: f32,
    jaw: Shape,
    wide: Shape,
    round: Shape,
    press: Shape,
    bite: Shape,
    show: Shape,
    tip: Shape,
    out: Shape,
}
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields, default)]
pub struct ExprDesc {
    pub shape: Shape,
    /// Haltung des Kopfes: drehen, heben, neigen in Grad
    pub head: [f32; 3],
    /// Blick neben das Ziel: rechts, hoch in Grad
    pub gaze: [f32; 2],
    pub flush: f32,
    /// Größe der Pupille, 1 = normal
    pub pupil: Option<f32>,
    /// So viel seltener (über 1) oder häufiger wird geblinzelt
    pub blink: Option<f32>,
    /// Unruhe der Augen
    pub restless: Option<f32>,
    /// So viel davon bleibt, während die Figur spricht, 1 = alles
    pub talk: Option<f32>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FoldDesc {
    forehead: Shape,
    crow: Shape,
    cheek: Shape,
    chin: Shape,
    brow: Shape,
    nose: Shape,
    mouth: Shape,
    neck: Shape,
}

/// Ein Ausdruck, fertig aufgelöst
#[derive(Clone, Debug)]
pub struct Expr {
    pub shape: Mix,
    pub desc: ExprDesc,
}

/// Datei eines Gesichts, auf die Regler eines Netzes bezogen
#[derive(Clone, Debug)]
pub struct FaceKind {
    pub desc: FaceDesc,
    pub controls: Controls,
    pub expressions: BTreeMap<String, Expr>,
    /// Lippenkanäle in der Reihenfolge von `Lips`
    pub speech: [Mix; 8],
    /// Je Falte links und rechts
    pub folds: [Mix; 16],
}

fn merge(a: &mut toml::Table, b: toml::Table, deep: usize) {
    for (k, v) in b {
        match (a.get_mut(&k), v) {
            (Some(toml::Value::Table(a)), toml::Value::Table(b)) if deep > 0 => merge(a, b, deep - 1),
            (_, v) => {
                a.insert(k, v);
            }
        }
    }
}

impl FaceDesc {
    /// `own`: Inhalt der eigenen Datei, leer = nur das eingebaute Gesicht
    pub fn parse(own: &str) -> Result<Self> {
        let mut t: toml::Table = include_str!("default.toml").parse().context("the built-in face")?;
        // Ganze Ausdrücke ersetzen sich, Gruppen mischen sich
        merge(&mut t, own.parse()?, 1);
        Ok(t.try_into()?)
    }
}

impl FaceKind {
    pub fn new(desc: FaceDesc, mut controls: Controls) -> Result<Self> {
        desc.shapes.iter().try_for_each(|(n, to)| controls.link(n, to)).context("[shapes]")?;
        let resolve = |s: &Shape| -> Result<Mix> {
            let mut out: Mix = vec![];
            for (n, w) in s {
                for (i, k) in controls.find(n)? {
                    match out.iter_mut().find(|o| o.0 == i) {
                        Some(o) => o.1 += w * k,
                        None => out.push((i, w * k)),
                    }
                }
            }
            Ok(out)
        };
        let expressions = desc
            .expressions
            .iter()
            .map(|(n, e)| {
                let shape = resolve(&e.shape).with_context(|| format!("[expressions.{n}]"))?;
                Ok((n.clone(), Expr { shape, desc: e.clone() }))
            })
            .collect::<Result<_>>()?;
        let s = &desc.speech;
        let mut speech: [Mix; 8] = Default::default();
        for (o, s) in speech.iter_mut().zip([&s.jaw, &s.wide, &s.round, &s.press, &s.bite, &s.show, &s.tip, &s.out]) {
            *o = resolve(s).context("[speech]")?;
        }
        let f = &desc.folds;
        let mut folds: [Mix; 16] = Default::default();
        let groups = [&f.forehead, &f.crow, &f.cheek, &f.chin, &f.brow, &f.nose, &f.mouth, &f.neck];
        for (k, s) in groups.into_iter().enumerate() {
            let all = resolve(s).context("[folds]")?;
            for (side, other) in ["Right", "Left"].into_iter().enumerate() {
                let here = all.iter().filter(|(i, _)| !controls.names()[*i].ends_with(other));
                folds[k * 2 + side] = here.copied().collect();
            }
        }
        Ok(Self { desc, controls, expressions, speech, folds })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_file_changes_only_what_it_names() {
        let d = FaceDesc::parse("[life]\nblink = 9.0\n[expressions.angry]\nshape = { jawOpen = 0.5 }").unwrap();
        let k = FaceKind::new(d, Controls::new(["jawOpen"].into_iter())).unwrap();
        assert_eq!((k.desc.life.blink, k.desc.life.breath), (9.0, 1.0));
        assert_eq!(k.expressions["angry"].shape.len(), 1);
        assert!(k.expressions.len() > 10 && k.speech.iter().take(6).all(|s| !s.is_empty()));
        assert!(FaceDesc::parse("[life]\nblnk = 1").is_err());
        let bad = FaceDesc::parse("[expressions.odd]\nshape = { smile = 1 }").unwrap();
        let e = FaceKind::new(bad, Controls::new([].into_iter())).unwrap_err();
        assert!(format!("{e:#}").contains("[expressions.odd]"), "{e:#}");
    }
    #[test]
    fn folds_have_two_sides() {
        let k = FaceKind::new(FaceDesc::parse("").unwrap(), Controls::new([].into_iter())).unwrap();
        let i = k.controls.at("mouthSmileLeft").unwrap();
        // Gruppe 2 (Wange): links hört auf das linke Lächeln, rechts nicht
        assert!(k.folds[4].iter().any(|m| m.0 == i) && !k.folds[5].iter().any(|m| m.0 == i));
    }
}

// Geschmack des Spielers, wie ihn die letzten Schritte lesen. Gegenstück: crates/skald-render/src/frame/post/look.rs
#pragma once

struct Look {
    float bloom, grain, aberration, vignette;
    float brightness, gamma;
    float backdrop; // 0 = scharf, 1 = Hintergrund eines Menüs
    float vision_strength;
    uint vision; // 0 aus, 1 Rot, 2 Grün, 3 Blau
    uint hdr; // 0 aus, 1 linear, 2 PQ
    float peak, paper; // Candela je Quadratmeter
};
/// So viel heller als weißes Papier darf eine Stelle werden
float headroom(Look* l) { return l->hdr != 0 ? max(l->peak / l->paper, 1) : 1; }

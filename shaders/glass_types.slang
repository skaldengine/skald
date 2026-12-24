// Was alle Schritte des Durchsichtigen teilen: Daten vom Programm. Gegenstück: frame/glass/mod.rs
#pragma once
#include "common.slang"

/// Kacheln von 8 × 8 Punkten mit Glas darin. args: Gruppen des indirekten Aufrufs
struct Tiles {
    uint args[4];
    uint list[1];
};
static const uint BEAM = 97; // Strahlen je Kante eines Lichtbündels
/// Ecke eines Lichtbündels: wo es auftrifft und wie viel Licht es trägt
struct Beam {
    float3 pos;
    float area; // Querschnitt vor dem Glas in m², 0 = trifft nichts
    float3 light;
    float pad;
};
struct Set {
    uint depth, normal, albedo, material, motion_out, hdr_out;
    uint back, back_mips; // Bild ohne Glas, nach unten immer unschärfer
    uint near_out, near; // Abstand der vordersten Fläche
    uint water, fog, prev_hdr, prev_depth;
    uint mask_out; // wie wenig dem alten Bild zu trauen ist
    uint tint_out, tint_old, motion, sun;
    uint react_out; // dasselbe für das Hochskalieren, siehe mask.slang
    uint glow_out, glow_old; // Licht im Trüben, über Bilder gemittelt, und wie viele es schon sind
    Tiles* tiles;
    uint* grid; // 64 Zeilen mit 64 Bit über dem Bild: Dort kann laut CPU Glas stehen
};
struct Push {
    Frame* f;
    Set* s;
    Beam* beams;
    uint behind; // 1: nur, was hinter dem Wasserspiegel liegt
    uint id; // Bündel: Nummer des Dings, sonst frei
    uint2 lo, hi; // Ausschnitt in Bildpunkten
    float3 from; // Bündel: Lampe, oder Richtung der Sonne
    float size; // Bündel: halbe Breite, unter 0 = Lampe
    float3 mid;
    float reach;
    float3 light;
};
[[vk::push_constant]] Push pc;

/// Wird an dieser Stelle gespart? T_GLASS_… in common.slang
bool saves(Frame* f, uint what) { return (f->tests & what) == 0; }

/// Blick nach vorn
float3 ahead(Frame* f) { return -float3(f->view[2].xyz); }

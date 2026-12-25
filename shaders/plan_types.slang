// Was im laufenden Spiel auf den Boden gemalt wird: Straßen, Höfe, Farbkarten, Linien. Gegenstück:
// crates/skald-render/src/view/plan.rs
#pragma once
#include "scene_ref.slang"

/// Eine Straße oder ein Hof
struct Strip {
    uint material; // NONE: nichts malen
    float half_width;
    float rut; // Abstand der Radspuren von der Mitte, 0 = keine
    uint color; // Farbe der Übersicht, Deckung im letzten Byte
};
/// Vorschau und Auswahl: ein Strich, oder ein Ring, wenn beide Enden gleich sind
struct PlanLine {
    float2 a, b;
    float width; // halbe Breite, beim Ring sein Radius
    uint color;
};
struct Plan {
    Ref<uint> grid; // je Punkt: Abstand zum Rand in den unteren 12 Bit, darüber die Nummer der Straße
    Ref<Strip> strips;
    Ref<uint> colors; // Farbkarte, 0 = aus
    Ref<PlanLine> lines;
    float2 from; // Mitte des ersten Punkts
    float per_m;
    uint w;
    uint h;
    float2 color_from;
    float color_per_m;
    uint cw;
    uint ch;
    uint lines_n;
    uint pad;
    float4 lines_box; // kleinste und größte Ecke aller Linien
};

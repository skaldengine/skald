// Was alle Schritte des Strömungsgitters teilen: Daten vom Programm. Welche Bilder a bis d sind, steht an jedem
// Schritt.
// Gegenstück: crates/skald-render/src/frame/flow/mod.rs
#pragma once
#include "flow_grid.slang"

struct Push {
    Frame* f;
    FlowGrid* g; // eines, beim Zeichnen alle von nah nach fern
    uint a, b, c, d;
    uint n; // Zahl der Gitter, nur beim Zeichnen
    uint turn; // Druck: welche Hälfte der Zellen. Wände: Richtung der Strahlen
    uint depth;
    uint pane; // siehe pane_side.slang
    uint2 size; // des Bildes, in das gezeichnet wird
    uint every; // so viele Bildpunkte je Kante teilen sich dort einen
    float fine; // Anteil der Schritte entlang des Blicks
};
[[vk::push_constant]] Push pc;

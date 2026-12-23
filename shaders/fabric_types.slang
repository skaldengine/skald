// Stoff im Material, siehe material_fabric.slang. Gegenstück: crates/skald-render/src/res/fabric.rs
#pragma once
#include "paint_types.slang"

/// Was Stoff ausmacht, gilt mit M_FABRIC
struct Fabric {
    float3 sheen; // Farbe des Flaums, unter 0: aus der Farbe des Stoffs
    float fuzz; // wie viel Flaum
    float soft; // wie sehr er Licht verteilt, statt zu glänzen
    float drape; // lange Falten nach unten
    float thread; // Dicke eines Fadens in Metern
    uint weave; // 0 = keine, 1 Leinwand, 2 Köper, 3 Atlas, 4 Maschen
};
static const uint M_FABRIC = 1u << 27;

/// Lack und Stoff schließen sich aus und teilen sich den Platz in der Tabelle
Fabric fabric_of(Paint p) {
    Fabric c;
    c.sheen = p.flip;
    c.fuzz = p.metal;
    c.soft = p.rough;
    c.drape = p.coat_rough;
    c.thread = p.flakes;
    c.weave = uint(p.flake_size + .5);
    return c;
}

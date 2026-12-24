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
    bool neutral; // farbiges Licht macht ihn nur heller
};
static const uint M_FABRIC = 1u << 27;

/// Achsen auf der Fläche, gegen die der Lauf der Fäden gemessen wird: x zeigt bergauf
void thread_frame(float3 n, out float3 x, out float3 y) {
    x = float3(0, 1, 0) - n * n.y;
    if (dot(x, x) < .0025) x = float3(1, 0, 0) - n * n.x;
    x = normalize(x);
    y = cross(n, x);
}
/// Im Kanal der Streuung: kein Atlas, sondern Stoff, der die Farbe des Lichts nicht annimmt
static const float NEUTRAL = 1;
/// Richtung der Fäden aus dem Kanal der Streuung, siehe satin_way()
float3 thread_dir(float3 n, float way) {
    float3 x, y;
    thread_frame(n, x, y);
    float a = (way * 255 - 1) / 253 * 3.14159265;
    return x * cos(a) + y * sin(a);
}

/// Lack und Stoff schließen sich aus und teilen sich den Platz in der Tabelle
Fabric fabric_of(Paint p) {
    Fabric c;
    c.sheen = p.flip;
    c.fuzz = p.metal;
    c.soft = p.rough;
    c.drape = p.coat_rough;
    c.thread = p.flakes;
    c.weave = uint(p.flake_size + .5);
    c.neutral = p.peel > .5;
    return c;
}

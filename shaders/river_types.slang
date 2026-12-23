// Was alle Durchgänge der Strömung teilen: Daten vom Programm, Größe des Rasters und Lesen aus dem Raster.
#pragma once
#include "common.slang"

/// Ein Tropfen (kind 0) oder ein Schwaden Dunst (kind 1)
struct Spray {
    float3 pos;
    float life;
    float3 vel;
    float size;
    float sun;
    float kind;
    float age;
    float seed;
};
/// a bis d: Bilder, welche es sind steht bei jedem Durchgang
struct Push {
    Frame* f;
    Fall* falls;
    Spray* spray;
    float2 corner;
    float cell;
    float dt;
    float2 shift;
    uint falls_n;
    uint fresh;
    uint a, b, c, d;
    uint flow_map;
    uint n;
    float pad;
    /// Zähler, aus dem gewürfelt wird
    uint turn;
    /// Verschiebung der Welt seit dem letzten Bild
    float2 moved;
};
[[vk::push_constant]] Push pc;

/// Zellen je Seite
static const int R = 512;

/// Wert einer Zelle, am Rand die nächste gültige
#define LOADT(t, q) T2[t].Load(int3(clamp(q, int2(0), int2(R - 1)), 0))

/// Ort einer Zelle in der Welt
float2 at_cell(float2 p) { return (p + .5) * pc.cell + pc.corner; }
/// Wert zwischen den Zellen
float4 lin(uint t, float2 p) { return T2[t].SampleLevel(S_LINEAR, (p + .5) / float(R), 0); }

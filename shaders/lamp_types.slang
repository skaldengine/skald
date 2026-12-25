// Lampen: Speicherlayout und das Lichtgitter. Gegenstück: crates/skald-render/src/lamps/gpu.rs
#pragma once
#include "scene_ref.slang"

/// Kleines Stück einer leuchtenden Fläche (Lampe der Art L_MESH), alle Stücke einer Lampe sind gleich stark
struct Patch {
    float3 pos;
    uint normal;
    float wide; // Halbmesser der Scheibe, auf der sich das Licht des Stücks verteilt, 0 = ein Punkt
};
struct Light {
    float3 pos;
    float radius;
    float3 color; // Lichtstärke in Richtung der Achse
    float range;
    float3 dir; // Achse
    float cone; // Kosinus der äußeren Kante, -2 = strahlt überallhin
    float3 side; // zweite Achse: Breite der Fläche, Oben des Projektors
    float inner; // Kosinus der inneren Kante
    float2 size; // halbe Kanten der Fläche. Röhre: halbe Länge
    uint kind;
    uint tex; // Projektorbild, Bild auf der Fläche oder Profil einer echten Leuchte
    Ref<Patch> patches;
    uint patches_n;
    uint flags;
    float gap; // so nah an der Quelle wirft nichts Schatten
    float fog; // Stärke im Nebel
    float shine; // Lichtstärke → Leuchtdichte der Fläche
    float fresh; // 1 = hat sich seit dem letzten Bild stark geändert
};
static const uint L_POINT = 0;
static const uint L_SPOT = 1;
static const uint L_RECT = 2;
static const uint L_DISC = 3;
static const uint L_TUBE = 4;
static const uint L_MESH = 5;
/// Die unteren acht Bits sind die Lichtkanäle
static const uint LF_BOTH = 256; // leuchtet nach beiden Seiten
static const uint LF_BARE = 512; // wirft keinen Schatten
static const uint LF_PROFILE = 1024; // tex ist ein Profil: Winkel zur Achse, Winkel darum
static const uint LF_KEYED = 2048;

/// Vier Würfel aus 16³ Zellen um die Kamera, jeder viermal so groß wie der vorige
static const uint GRID = 16;
static const uint GRID_CELLS = GRID * GRID * GRID;
static const uint GRID_LEVELS = 4;
/// Platz in der Liste einer Zelle, und wo die Listen eines Würfels beginnen
uint grid_cap(uint level) { return 32 * (level + 1); }
uint grid_first(uint level) { return GRID_CELLS * 16 * level * (level + 1); }
/// Eine Lampe in der Liste einer Zelle
struct Entry {
    uint light; // Platz der Lampe, darüber die bis hier aufgelaufene Stärke (0 bis 65535)
    float weight; // 1 = sicher in der Liste. Volle Listen sind eine Stichprobe, dann zählt sie mehr
};
struct Lamps {
    float4 level[4]; // Ecke des Würfels, 1 / Kante einer Zelle
    Ref<uint> cells; // Zahl der Einträge je Zelle
    Ref<Entry> entries;
    Ref<uint> shown; // Plätze der Lampen mit sichtbarer Fläche
    uint slots; // Plätze, auch leere
    uint count; // brennende Lampen
    uint shown_n;
    uint channels; // 1 = manche Lampe meint nicht alles
    uint first; // Platz der hellsten Lampe
    uint pad;
    Ref<float4> balls; // Kugel um jede sichtbare Fläche, in der Reihenfolge von shown
};

// Entwicklung des Bildes: was Belichtung, Farbstimmung, Streulicht und Unschärfe teilen.
// Gegenstück: crates/skald-render/src/frame/develop/data.rs
#pragma once
#include "common.slang"

/// Tönung eines Helligkeitsbereichs: Farbe mal Helligkeit, Sättigung
struct Tone {
    float4 v;
};
struct Develop {
    // Belichtungsmesser
    float meter_strength, meter_min, meter_max, to_light;
    float to_dark, skip_low, skip_high, slow;
    float zones[12];
    // Örtliche Belichtung: Bild der Geraden (NONE = aus), Stufen für Helles und Dunkles
    uint local_map;
    float highlights, shadows, detail;
    // Farbtabelle dieses Bildes, Streulicht
    uint table;
    float bloom, spread, dirt;
    uint dirt_map, glare_map;
    float flares, streak;
    float4 streak_color;
    // Farbstimmung, nur zum Backen der Tabelle
    float4 balance[3];
    Tone low, mid, high;
    float2 split;
    float vibrance, lut_strength;
    uint lut[2];
    float lut_mix, contrast;
    float3 lift;
    float saturation;
    float* curves; // vier mal CURVE Werte: alle, Rot, Grün, Blau
    // Objektiv: Unschärfe in Bildhöhen (sehr fern, höchstens), Lamellen, Drehung, Katzenauge, Stauchung
    float2 blur;
    float blades, turn, cats_eye, squeeze;
};
static const uint CURVE = 64;
static const uint TABLE = 48; // Kante der Farbtabelle

// Gesicht einer Figur: Formziele und was sie an der Haut verändern. Gegenstück: crates/skald-render/src/res/face.rs
#pragma once
#include "scene_ref.slang"

struct Face {
    Ref<uint> slot; // Platz je Ecke
    Ref<int> now;   // Summe aller Ziele je Platz: Ort x, y, z, Normale x, y, z in Festkomma, 0 = keines bewegt sich
    Ref<int> prev;  // dasselbe im letzten Bild
    uint2 pad;
    float4 folds[4]; // Stärke der 16 Faltengruppen
    float wet;       // Schweiß, Regen
    float tears;     // Tränenspur unter den Augen, 0..1 = so weit gelaufen
    float flush;     // Röte, negativ = blass
    float pupil;     // Größe der Pupille, 1 = normal
};

#ifndef WEB
static const float FACE_ONE = 16777216; // 2^24, siehe morph.slang

/// Verschiebung (oben) und Änderung der Normale (unten) einer Ecke
float2x3 face_move(uint* slot, int* sum, uint v) {
    uint s = slot[v];
    if (sum == nullptr || s == 0xffffffff) return float2x3(0);
    int* p = sum + s * 6;
    return float2x3(float3(p[0], p[1], p[2]), float3(p[3], p[4], p[5])) / FACE_ONE;
}
#endif

// Schalter im Material: Formen, die zu Lebewesen gehören
static const uint M_SKIN = 1u << 20;
static const uint M_TEETH = 1u << 21;
static const uint M_EYE = 1u << 22;
static const uint M_HAIR = 1u << 23;
static const uint M_FOLD_MAPS = 1u << 24; // Haut mit Faltenkarten in den Lagen b und c
static const uint M_BODY = M_SKIN | M_TEETH | M_EYE | M_HAIR;

// Kennungen im vierten Materialkanal. Unter .12 ist dort sonst nichts.
// Haut: y = Weite der Streuung / 2, z = wie dünn (Ohr = 1), geometrische Normale = glatte Normale
// Haar: y = Zufall je Strähne, geometrische Normale = Richtung des Haars
// Auge: y = 1 auf der Iris, geometrische Normale = Normale für das gestreute Licht
static const float K_SKIN = 5 / 255.;
static const float K_HAIR = 10 / 255.;
static const float K_EYE = 15 / 255.;
static const float K_FUR = 22 / 255.;
// Autolack: x = Klarlack, y = Anteil Metall, z = Rauheit des Grundlacks, Emission = Flocken, siehe material_paint.slang
static const float K_PAINT = 29 / 255.;
// Stoff mit `fabric`: dazwischen, wie weich er ist, z = Lauf der Fäden im Atlas, sonst 0,
// Emission = Flaum, siehe material_fabric.slang. Anderer Stoff: 64 / 255
static const float K_FABRIC = 36 / 255.;
static const float K_FABRIC_SOFT = 58 / 255.;
bool is_fabric(float w) { return w > 34.5 / 255. && w < 59.5 / 255.; }
bool is_kind(float w, float k) { return abs(w - k) < .008; }

/// Wie viel Licht durch `mm` Millimeter Haut dringt: Rot kommt am weitesten
float3 through_skin(float mm) { return exp(-mm * float3(.28, .85, 1.3)); }
/// Dasselbe, wenn nur der rote Anteil bekannt ist
float3 through_red(float r) { return pow(max(r, 1e-5), float3(1, 3.04, 4.64)); }

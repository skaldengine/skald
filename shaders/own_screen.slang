// Ein Schritt des Spiels über das ganze Bild, siehe `[[screen]]` in docs/en/shaders.md. Den Einstieg schreibt
// crates/skald-render/src/own/text.rs dazu.
#pragma once
#include "math.slang"
#include "own_api.slang"
#include "view.slang"

namespace own {

/// Ein Bildpunkt
struct Pixel {
    float2 uv; // 0 bis 1, von links oben
    float3 color;
    int2 id;
    float2 size; // des Bildes, in Bildpunkten
    float2 texel; // Breite und Höhe eines Bildpunkts in uv
    float distance; // zur Kamera, in Metern. Der Himmel ist sehr weit weg
    float3 world; // was dort steht, in der Welt
    float3 view; // Richtung vom Auge dorthin
    float3 eye; // Ort der Kamera
    bool sky;
    float white; // so hell ist Weiß an dieser Stelle des Bildes
    float time; // Sekunden

    Frame* f;
    uint image, depth, normals;

    float depth_of(float2 q) { return T2[depth].SampleLevel(S_POINT, saturate(q), 0).x; }
    /// Das Bild an anderer Stelle, wie es vor diesem Schritt war
    float3 at(float2 q) { return T2[image].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    float3 world_at(float2 q) { return world_of(f, saturate(q), depth_of(q)); }
    float distance_at(float2 q) { return length(world_at(q) - f->cam); }
    /// Normale der Fläche in der Welt, 0 am Himmel
    float3 normal_at(float2 q) {
        if (depth_of(q) <= 0) return 0;
        return oct_dec(T2[normals].SampleLevel(S_POINT, saturate(q), 0).xy * 2 - 1);
    }
};
}

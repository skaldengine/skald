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
    uint2* visible; // je Cluster im Bild: Ding, Cluster
    uint* things; // je Ding seine Nummer in der Welt, in den oberen acht Bit seine Marke
    uint count;
    uint image, depth, normals, motion, albedo, material, vis;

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
    /// So weit ist es seit dem letzten Bild gewandert, in uv. Am Himmel zählt nur die Kamera
    float2 motion_at(float2 q) {
        float2 m = T2[motion].SampleLevel(S_POINT, saturate(q), 0).xy;
        if (any(m != 0) || depth_of(q) > 0) return -m;
        float4 o = mul(f->vp_prev, float4(world_at(q), 1));
        return o.w > 0 ? saturate(q) - (o.xy / o.w * .5 + .5) : float2(0);
    }
    /// Farbe des Materials ohne Licht, schwarz am Himmel
    float3 base_at(float2 q) {
        return depth_of(q) > 0 ? T2[albedo].SampleLevel(S_POINT, saturate(q), 0).rgb : float3(0);
    }
    /// Rauheit und Metall des Materials
    float rough_at(float2 q) { return T2[material].SampleLevel(S_POINT, saturate(q), 0).x; }
    float metal_at(float2 q) { return T2[material].SampleLevel(S_POINT, saturate(q), 0).y; }
    /// Welche Zeile in der Liste der Dinge, und was dort steht. Halme und Himmel stehen nicht darin
    uint known_at(float2 q) {
        uint n = TU[vis].Load(int3(clamp(int2(saturate(q) * f->res), int2(0), int2(f->res) - 1), 0));
        if (n == 0) return 0;
        uint t = visible[(n - 1) >> 7].x & 0x1fffff; // wie thing_at() in cluster.slang
        return t < count ? things[t] : 0;
    }
    /// Nummer des Dings, das dort zu sehen ist, 0 = keines. Sie taugt zum Vergleichen
    uint thing_at(float2 q) { return known_at(q) & 0xffffff; }
    /// `mark` dieses Dings, 0 bis 255
    uint mark_at(float2 q) { return known_at(q) >> 24; }
};
}

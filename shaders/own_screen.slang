// Ein Schritt des Spiels über das ganze Bild, siehe `[[screen]]` in docs/en/shaders.md. Den Einstieg schreibt
// crates/skald-render/src/own/text.rs dazu.
#pragma once
#include "math.slang"
#include "own_api.slang"
#include "own_sight.slang"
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
    float dt; // seit dem letzten Bild, 0 in einer Pause
    float3 sun, sun_dir; // Licht der Sonne ohne Schatten, und die Richtung zu ihr
    int turn, turns; // wievielter Durchgang mit `repeat`, ab 0, und wie viele es sind
    bool first; // Das eigene Bild ist neu, in ihm steht noch nichts

    Frame* f;
    uint2* visible; // je Cluster im Bild: Ding, Cluster
    uint* things; // je Ding seine Nummer in der Welt, in den oberen acht Bit seine Marke
    uint count;
    uint image, depth, normals, motion, albedo, material, vis;
    uint mine, shade, near_light, mirror;

    float depth_of(float2 q) { return T2[depth].SampleLevel(S_POINT, saturate(q), 0).x; }
    /// Das Bild an anderer Stelle, wie es vor diesem Schritt war
    float3 at(float2 q) { return T2[image].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    /// Das eigene Bild nach dem letzten Durchgang, beim ersten: wie es das letzte Bild hinterließ
    float4 old(float2 q) { return mine == NONE ? float4(0) : T2[mine].SampleLevel(S_LINEAR, saturate(q), 0); }
    float4 old_cell(int2 c) {
        return mine == NONE ? float4(0) : T2[mine].Load(int3(clamp(c, int2(0), int2(size) - 1), 0));
    }
    /// Kommt die Sonne dort an? 0 bis 1
    float lit_at(float2 q) { return T2[shade].SampleLevel(S_LINEAR, saturate(q), 0).x; }
    /// Alles andere Licht, das dort ankommt, und das Spiegelbild
    float3 around_at(float2 q) { return T2[near_light].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    float3 mirror_at(float2 q) { return T2[mirror].SampleLevel(S_LINEAR, saturate(q), 0).rgb; }
    /// Ein Strahl von from in Richtung dir, höchstens far Meter weit
    Hit ray(float3 from, float3 dir, float far = 100) { return own_look(f, from, dir, far); }
    /// Sieht man von a nach b?
    bool free(float3 a, float3 b) { return own_free(f, a, b); }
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

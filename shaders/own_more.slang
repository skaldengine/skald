// Was der Shader eines Spiels an Teilchen und leuchtenden Bändern kennt. Beschrieben in docs/en/shaders.md.
#pragma once
#include "own_api.slang"

namespace own {

/// Ein Bildpunkt auf dem Viereck eines Teilchens
struct Particle {
    float2 uv; // von -1 bis 1, y zeigt auf dem Bildschirm oder in Flugrichtung nach oben
    float age; // 0 bis 1
    float random; // 0 bis 1, bei jedem anders
    float4 color; // aus dem Effekt, mit Verlauf und Ein- und Ausblenden
    float3 light; // was ihn beleuchtet, 1 bei `lit = 0`
    float size; // halbe Breite in Metern
    float3 world;
    float3 view; // zum Auge
    float distance; // zur Kamera, in Metern
    float time; // Sekunden
    float room; // so weit ist es dahinter bis zur nächsten Fläche, in Metern
    float soft; // 0 dicht vor ihr, 1 im Abstand `soft` des Effekts
    float pixel; // Breite eines Bildpunkts in uv
};
/// Ein Bildpunkt auf einem Band
struct Ribbon {
    float2 uv; // siehe docs/en/shaders.md, je nach part
    float way; // Weg am Band entlang, in Metern
    int part; // 0 Spur, 1 Blitz, 2 Ring, 3 Warnkreis, 4 stehende Kante des Rings
    float4 color;
    float3 world;
    float distance;
    float time;
    float room;
    float pixel;
};
}

/// Farbe eines Spiels, mit der niemand etwas kaputt machen kann. a: so viel verdeckt sie
float4 own_clean(float4 c) {
    if (!all(isfinite(c))) return 0;
    return float4(clamp(c.rgb, 0, 6e4), saturate(c.a));
}

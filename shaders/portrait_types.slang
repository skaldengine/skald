// Bilder eines Baums aus vielen Richtungen: Was sie enthalten und wie Richtung und Bild zusammengehören. Aufgenommen
// werden sie in portrait_bake.slang, gezeichnet in portrait.slang. Gegenstück: crates/skald-render/src/frame/portraits
#pragma once
#include "math.slang"

/// Bilder je Kante eines Bogens und Bildpunkte je Kante eines Bildes. Alle Maße sind durch 16 teilbar: So mischen auch
/// die kleineren Stufen nie zwei Bilder
static const uint PORTRAIT_SIDE = 8;
static const uint PORTRAIT_EDGE = 80;
static const uint PORTRAIT_MIPS = 5;
/// Bäume, die eine Gruppe von Mesh-Shadern zeichnet
static const uint PORTRAIT_GROUP = 16;
/// So viel breiter als die Hüllkugel ist ein Bild: Sein Rand bleibt leer
static const float PORTRAIT_WIDE = 1.06;

/// Alle Farben sind mit der Deckung malgenommen, damit sie sich in kleineren Stufen richtig mischen
struct Portrait {
    float4 ball; // Hüllkugel im Modell
    uint color; // Farbe, Deckung
    uint shape; // Normale im Modell, Tiefe zum Betrachter hin
    uint inner; // offener Himmel, Durchscheinen, fester Schnee, was nach oben zeigt
    uint material; // Material seiner Blätter
};
/// Aus welcher Richtung ein Bild aufgenommen ist: die obere Halbkugel, auf ein Quadrat gefaltet. Der Rand des Bogens
/// ist der Horizont, denn so sieht man Bäume meistens
float3 portrait_dir(uint pic) {
    float2 e = float2(pic % PORTRAIT_SIDE, pic / PORTRAIT_SIDE) / float(PORTRAIT_SIDE - 1) * 2 - 1;
    float2 q = float2(e.x + e.y, e.x - e.y) * .5;
    return normalize(float3(q.x, max(1 - abs(q.x) - abs(q.y), 0), q.y));
}
/// Welches der drei nächsten Bilder für eine Richtung gilt, ausgewürfelt nach Nähe. Die Kantenglättung mittelt sie: So
/// springt nichts, wenn man um einen Baum herumgeht
uint portrait_pick(float3 to_eye, float dice) {
    float3 v = to_eye;
    v.y = max(v.y, 0);
    v /= max(abs(v.x) + v.y + abs(v.z), 1e-6);
    float2 g = saturate(float2(v.x + v.z, v.x - v.z) * .5 + .5) * float(PORTRAIT_SIDE - 1);
    uint2 b = min(uint2(g), PORTRAIT_SIDE - 2);
    float2 r = g - float2(b);
    bool right = r.x > r.y;
    float3 w = right ? float3(1 - r.x, r.x - r.y, r.y) : float3(1 - r.y, r.y - r.x, r.x);
    // Meist gilt das nächste, nur nahe der Mitte zwischen zweien wechseln sie sich ab
    w = w * w * w;
    dice *= w.x + w.y + w.z;
    uint2 k = b;
    if (dice >= w.x) k += dice < w.x + w.y ? (right ? uint2(1, 0) : uint2(0, 1)) : uint2(1, 1);
    return k.y * PORTRAIT_SIDE + k.x;
}
/// Stelle im Bogen. q: im Bild von -1 bis 1. In kleineren Stufen bleibt sie so weit vom Rand, dass kein Nachbar
/// mitzählt
float2 portrait_uv(uint pic, float2 q, float mip) {
    float rim = .5 * exp2(ceil(mip)), edge = float(PORTRAIT_EDGE);
    float2 at = clamp((q * .5 + .5) * edge, rim, edge - rim);
    return (at + float2(pic % PORTRAIT_SIDE, pic / PORTRAIT_SIDE) * edge) / (edge * float(PORTRAIT_SIDE));
}

// Arbeit in einer Kachel mit Glas verteilen. Jeder zweite Punkt wird verfolgt, im Schachbrett und jedes Bild andere.
// Die übrigen mitteln ihre Nachbarn, wo die sich einig sind. An Kanten und wo es funkelt, werden auch sie verfolgt. Was
// verfolgt wird, rückt an den Anfang der Gruppe: So rechnen auf der Karte keine leeren Bahnen mit.
#pragma once
#include "glass_types.slang"
#include "math.slang"

/// Was ein Blick gebracht hat, noch ohne den Nebel davor
struct Cast {
    float3 c; // alles außer dem, was gerade hindurchkommt
    float blur; // Unschärfe des Bildes dahinter in Bildpunkten
    float3 keep; // so viel kommt gerade hindurch, 0 = der Blick wurde gebrochen
    uint kind; // 0 = nichts zu sehen, sonst Material + 1, bei gebrochenem Blick mit BENT
    float4 glow; // Licht in Trübem für die nächsten Bilder
    float2 off; // Versatz des Bildes dahinter
    float2 way; // Weg der Fläche seit dem letzten Bild
    float mask; // wie wenig dem alten Bild zu trauen ist, wo nur Glas zu sehen ist
};
static const uint BENT = 1u << 31;
static const uint NOBODY = 64;

groupshared Cast CAST[64];
groupshared float NEAR[64]; // Abstand der vordersten Fläche, 0 = keine
groupshared uint LIST[64]; // wer in dieser Runde verfolgt wird
groupshared uint COUNT;

/// Punkt k verfolgen lassen
void enlist(uint k, bool pack) {
    uint at = k;
    if (pack) InterlockedAdd(COUNT, 1, at);
    LIST[at] = k;
}
/// Farbe ungefähr so, wie sie auf dem Bildschirm zählt
float3 shown(Frame* f, float3 c) {
    c *= f->exposure;
    return c / (1 + c);
}
/// Mittel der Nachbarn in der Kachel. false: Sie zeigen Verschiedenes, der Punkt braucht einen eigenen Blick
bool borrow(Frame* f, int2 at, out Cast o) {
    static const int2 SIDE[4] = { int2(-1, 0), int2(1, 0), int2(0, -1), int2(0, 1) };
    o = {};
    float z = NEAR[at.y * 8 + at.x], n = 0;
    float3 lo = 1, hi = 0, dark = 1, light = 0;
    for (uint k = 0; k < 4; k++) {
        int2 q = at + SIDE[k];
        if (any(q < 0) || any(q > 7)) continue;
        uint i = q.y * 8 + q.x;
        Cast c = CAST[i];
        if (c.kind == 0 || (n > 0 && c.kind != o.kind) || abs(NEAR[i] - z) > z * .02 + .002) return false;
        float3 s = shown(f, c.c);
        lo = min(lo, s);
        hi = max(hi, s);
        dark = min(dark, c.keep);
        light = max(light, c.keep);
        o.kind = c.kind;
        o.c += c.c;
        o.blur += c.blur;
        o.keep += c.keep;
        o.glow += c.glow;
        o.off += c.off;
        o.way += c.way;
        o.mask += c.mask;
        n += 1;
    }
    if (n < 2 || any(hi - lo > .06) || any(light - dark > .06)) return false;
    float w = 1 / n;
    o.c *= w;
    o.blur *= w;
    o.keep *= w;
    o.glow *= w;
    o.off *= w;
    o.way *= w;
    o.mask *= w;
    return true;
}

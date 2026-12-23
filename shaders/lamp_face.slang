// Flächen aus den Zwischenbildern lesen, für die Wahl der Lampen. Dazu die Stellschrauben dieser Wahl.
#pragma once
#include "cluster.slang"
#include "restir.slang"
#include "view.slang"

static const uint LAMPS_ALL = 12; // bis hierher wird jede Lampe der Zelle geprüft
static const uint LAMPS_DRAWN = 8; // sonst so viele Lose je Punkt
static const uint LAMPS_MEMORY = 20; // so viele Bilder zählt die Wahl von früher höchstens

/// ng: Normale der Form ohne Relief
LampSurf read_face(Frame* f, int2 px, float3 p, uint normal, uint material, uint albedo, out float3 ng) {
    float4 nn = T2[normal].Load(int3(px, 0)) * 2 - 1;
    ng = oct_dec(nn.zw);
    LampSurf s = face_of(p, oct_dec(nn.xy), normalize(f->cam - p), T2[albedo].Load(int3(px, 0)).rgb,
        T2[material].Load(int3(px, 0)));
    if (s.eye) {
        s.nd = ng;
        ng = s.n;
    }
    return s;
}
/// Lichtkanäle des Dings in einem Bildpunkt. Nachsehen muss nur, wer Lampen hat, die nicht alles meinen
uint channels_at(Frame* f, uint vis, uint2* visible, int2 px) {
    if (f->lamps->channels == 0) return 255;
    uint n = TU[vis].Load(int3(px, 0));
    return n > 0 ? f->instances[thing_at(visible, n)].channels : 255;
}
/// Lampen, die hier zuletzt verdeckt waren, bekommen weniger Lose, aber nie keine
float dim(uint dark, uint lamp) { return (dark & 0xffff) == lamp || dark >> 16 == lamp ? .12 : 1; }
uint learn(uint dark, uint lamp, bool hidden) {
    bool a = (dark & 0xffff) == lamp, b = dark >> 16 == lamp;
    if (hidden) return a || b ? dark : dark << 16 | lamp;
    return (a ? 0xffff : dark & 0xffff) | (b ? 0xffff0000 : dark & 0xffff0000);
}

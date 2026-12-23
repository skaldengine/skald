// Was fliegt, wird bei Glas im Bild zweimal gezeichnet: erst was dahinter ist, das Glas nimmt es mit in sein Bild,
// dann was davor ist.
#pragma once
#include "common.slang"

/// Falsche Seite für diesen Durchgang? pane: vorderste Fläche von Glas << 2, dazu 1: nur dahinter, 2: nur davor.
/// 0: kein Glas, alles auf einmal. px: Bildpunkt, w: Tiefe
bool other_side(uint pane, float2 px, float w) {
    uint side = pane & 3;
    if (side == 0) return false;
    float z = abs(T2[pane >> 2].Load(int3(px, 0)).x);
    return side == 1 ? z == 0 || w <= z : z > 0 && w > z;
}
/// Dasselbe für die Mitte eines ganzen Teils: Wer hier ausscheidet, muss nicht erst beleuchtet werden
bool other_side(Frame* f, uint pane, float3 p) {
    if ((pane & 3) == 0) return false;
    float4 q = mul(f->vp, float4(p, 1));
    return q.w > f->near && other_side(pane, (q.xy / q.w * .5 + .5) * f->res, q.w);
}

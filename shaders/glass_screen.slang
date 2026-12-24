// Wo ein Blick endet, der den letzten Körper aus Glas verlassen hat: meist an etwas, das schon im Bild steht. Dann
// genügt das Tiefenbild, und der Strahl durch die ganze Welt entfällt.
#pragma once
#include "glass_types.slang"

/// Eine Stelle im Bild, an der ein Blick endet
struct Spot {
    bool any;
    float t, w; // Strecke dorthin und Tiefe von der Kamera aus
    float2 at;
};
/// Ab dieser Strecke ist es der Himmel
static const float SKYWARD = 1e4;

/// Tiefe dessen, was an dieser Stelle im Bild steht
float depth_at(Frame* f, float2 at) { return f->near / max(T2[pc.s->depth].SampleLevel(S_POINT, at, 0).x, 1e-7); }
/// Wo ein Ort im Bild liegt und wie tief. false: gar nicht
bool place_of(Frame* f, float3 p, out float2 at, out float w) {
    float4 q = mul(f->vp, float4(p, 1));
    w = q.w;
    at = q.xy / max(q.w, 1e-6) * .5 + .5;
    return q.w > f->near && all(at > .002) && all(at < .998);
}
/// Dem Blick von Schätzung zu Schätzung folgen, bis die Tiefe des Bildes zu ihm passt. guess: erste Schätzung der
/// Strecke, loose: erlaubter Fehler als Anteil der Tiefe, sure: unterwegs nachsehen, ob er hinter etwas verschwindet
Spot pictured(Frame* f, float3 o, float3 d, float guess, float loose, bool sure) {
    float3 e = -float3(f->view[2].xyz);
    float from = dot(o - f->cam, e), ahead_ = dot(d, e);
    Spot s = {};
    // Quer oder zurück: Das steht nicht im Bild, oder die Schätzungen springen
    if (ahead_ < .12) return s;
    s.t = guess;
    for (uint k = 0; k < 4; k++) {
        if (!place_of(f, o + d * s.t, s.at, s.w)) return s;
        float z = depth_at(f, s.at);
        if (abs(z - s.w) < s.w * loose + .006) {
            s.any = true;
            break;
        }
        s.t = (z - from) / ahead_;
        if (s.t < .002) return s;
    }
    if (!s.any || !sure) return s;
    for (uint j = 1; j < 4; j++) {
        float2 at;
        float w;
        if (!place_of(f, o + d * min(s.t, 100) * (j * .25), at, w) || depth_at(f, at) < w * .99 - .004) {
            s.any = false;
            break;
        }
    }
    return s;
}

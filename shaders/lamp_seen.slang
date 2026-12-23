// Die leuchtenden Flächen der Lampen selbst: Was trifft ein Blick oder Strahl, bevor er auf ein Ding trifft?
#pragma once
#include "lamp_shape.slang"

/// t: Entfernung des Treffers, danach die der Lampe. c: ihre Leuchtdichte
bool lamp_seen(Frame* f, float3 o, float3 d, inout float t, out float3 c, out Light l) {
    c = 0;
    l = {};
    bool any = false;
    for (uint k = 0; k < f->lamps->shown_n; k++) {
        Light a = f->lights[f->lamps->shown[k]];
        float at;
        float3 e = lamp_face(a, o, d, at);
        if (at < .001 || at >= t) continue;
        t = at;
        c = e;
        l = a;
        any = true;
    }
    return any;
}
/// Rückseite einer Leuchtfläche, die nur nach vorn strahlt: dunkles Gehäuse
bool lamp_back(Light l, float3 d) {
    return (l.kind == L_RECT || l.kind == L_DISC) && (l.flags & LF_BOTH) == 0 && dot(d, l.dir) > 0;
}

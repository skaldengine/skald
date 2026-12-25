// Wo das Gras nach hinten dünner wird und aufhört, nimmt der Boden seine Farbe an. Sonst endete jede Wiese an einem
// Kreis um die Kamera. Gegenstück: crates/skald-render/src/land/look.rs
#pragma once
#include "land_types.slang"
#include "material_pixel.slang"

/// Der Boden `k` mit dem Gras, das hier nicht mehr steht. Rückgabe: wie viel davon Gras ist
float far_turf(inout Surf s, Work w, View<LandLook> l, uint k) {
    float4 t = l.turf[k];
    float far = l.ground[k].w;
    if (t.w <= 0 || w.dist <= far * .29) return 0;
    // Was dort noch steht, wie in `look` in fields.slang: Es lichtet sich, und an der Grenze dieses Bildes endet es
    float x = w.dist / far, end = l.turf_end;
    float stands = saturate(1.35 - 1.2 * x) * saturate((1.18 * end - x) / (.48 * end));
    // Flach darüber hinweg gesehen stehen die Halme voreinander: Dort sieht man vom Boden nichts
    float down = max(dot(w.n, w.view), .05);
    float k1 = (1 - exp(-t.w / down)) * (1 - stands) * smoothstep(.70, .79, w.n.y);
    // Von oben sieht man tief zwischen die Halme, wo es dunkel ist
    s.base = lerp(s.base, t.rgb * lerp(.95, .72, down), k1);
    s.rough = lerp(s.rough, .85, k1);
    s.metal *= 1 - k1;
    s.ao = lerp(s.ao, .88, k1);
    s.n = normalize(lerp(s.n, normalize(w.n + float3(0, .3, 0)), k1 * .75));
    return k1;
}

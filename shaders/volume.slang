// Lichtfeld: Licht aus allen Richtungen in der freien Luft, fünf Würfel um die Kamera. Gröber als der Lichtspeicher,
// dafür überall: für Nebel, Teilchen, Wasser und als letzter Rückhalt. Gefüllt in volume_update.slang.
#pragma once
#include "common.slang"
#include "math.slang"
#include "rooms.slang"

/// Mittlere Leuchtdichte aus allen Richtungen und wohin sie zeigt
struct Glow {
    float3 mean;
    float3 to; // Länge 0 bis 1
    float sure; // 0 = liegt im Fels oder ist noch leer
};
#ifdef RASTER
bool glow_at(Scene f, float3 p, float3 n, out Glow w) {
    w = {};
    return false;
}
#else
Glow glow_in(View<Indirect> g, uint k, float3 o) {
    float3 uv = o / (g.vol[k].w * float3(VOL_SIZE));
    float4 a = T3[g.vol_tex[k].x].SampleLevel(S_REPEAT, uv, 0), b = T3[g.vol_tex[k].y].SampleLevel(S_REPEAT, uv, 0);
    Glow w;
    w.sure = a.a;
    w.mean = a.rgb;
    w.to = b.rgb;
    return w;
}
/// Der feinste Würfel um p, am Rand in den nächsten überblendet. false: Nichts bekannt
bool glow_at(Scene f, float3 p, float3 n, out Glow w) {
    View<Indirect> g = view(f.indirect);
    w = {};
    float3 o = p - f.origin;
    float left = 1, inside;
    int room = room_at(f, p, inside);
    for (uint k = 0; k < VOL_LEVELS && left > .01; k++) {
        float size = g.vol[k].w;
        float3 q = o + n * size * .45;
        // Wer erst halb drinnen ist, etwa ein Wasserfall vor der Höhle, fragt auch nur halb drinnen
        if (room >= 0) q = lerp(q, off_walls(g.rooms[room], q + f.origin, size) - f.origin, inside);
        float3 e = VOL_SIZE * .5 - .6 - abs(q / size - g.vol[k].xyz);
        float in_ = saturate(min(e.x, min(e.y, e.z)) * .5);
        if (in_ <= 0) continue;
        Glow v = glow_in(g, k, q);
        // Wo Proben im Fels stecken, fragt man den gröberen Würfel mit
        float share = left * in_ * saturate(v.sure * 4) / max(v.sure, 1e-3);
        w.mean += v.mean * share;
        w.to += v.to * share;
        w.sure += v.sure * share;
        left -= v.sure * share;
    }
    if (w.sure < .02) return false;
    w.mean /= w.sure;
    w.to /= w.sure;
    return true;
}
#endif
/// Beleuchtung / PI einer Fläche mit Normale n
float3 glow_on(Glow w, float3 n) { return w.mean * max(1 + 2 * dot(w.to, n), .05); }

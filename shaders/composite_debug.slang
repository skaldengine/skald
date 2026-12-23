// Kontrollansichten für 'look --debug n': ein einzelnes Zwischenbild statt des fertigen.
#pragma once
#include "cache_cell.slang"
#include "composite_types.slang"
#include "math.slang"

/// Der Lichtspeicher an einer Stelle. 11: Zellen mit ihrem Licht, rot = fehlt. 12: Zahl der Messungen, blau = jung
float3 inspect_cache(Frame* f, float3 p, float3 n) {
    CacheKey k = cache_key(f, p, n, cache_level(f, p, 0), indoor_at(f, p) > .5 ? 1 : 0);
    uint s = f->indirect->on != 0 ? cache_find(f->indirect, k) : CACHE_NONE;
    if (s == CACHE_NONE) return float3(.2, 0, 0);
    float4 c = cache_light(f->indirect, s);
    if (f->debug == 12) return lerp(float3(.02, .05, .8), float3(.9, .7, .1), saturate(c.a / 64));
    return c.rgb * f->exposure * lerp(.22, .38, float(pcg(k.key) & 255) / 255);
}
/// z: Tiefenwert, d: Blickrichtung, t: Entfernung
float3 inspect(Frame* f, int2 px, float z, float3 d, float t) {
    if (z <= 0) return 0;
    float4 al = T2[pc.albedo].Load(int3(px, 0)), m = T2[pc.material].Load(int3(px, 0));
    float4 nn = T2[pc.normal].Load(int3(px, 0)) * 2 - 1;
    float3 c;
    switch (f->debug) {
    case 1: // Farbe
        return al.rgb;
    case 2: // Normale
        c = oct_dec(nn.xy) * .5 + .5;
        return c * c;
    case 3: // Rauheit, Metall, Streuung
        return m.xyz;
    case 4: // Licht ohne Farbe
        c = f->sun_color * T2[pc.sun].Load(int3(px, 0)).x * saturate(dot(oct_dec(nn.xy), f->sun_dir)) / PI;
        return (T2[pc.diff].Load(int3(px, 0)).rgb * al.a + c) * f->exposure * .3;
    case 5: // Verdeckung
        return al.aaa * al.a;
    case 7: // Eckenfarben auf der Form
        return al.rgb * al.rgb * (.25 + .75 * saturate(dot(oct_dec(nn.zw), -d)));
    case 11:
    case 12:
        return inspect_cache(f, f->cam + d * t, oct_dec(nn.zw));
    case 13: // Was das Lichtfeld ohne einen Strahl weiß
        return ambient_at(f, f->cam + d * t, oct_dec(nn.xy)) * f->exposure * .3;
    default: // Entfernung
        c = exp(-t / 40);
        return c * c;
    }
}

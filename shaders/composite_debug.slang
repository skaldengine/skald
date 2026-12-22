// Kontrollansichten für 'look --debug n': ein einzelnes Zwischenbild statt des fertigen.
#pragma once
#include "composite_types.slang"
#include "math.slang"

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
    default: // Entfernung
        c = exp(-t / 40);
        return c * c;
    }
}

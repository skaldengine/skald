// Ganz zuletzt, auch über der Oberfläche: Farben für Sehschwächen, Gamma, Umrechnung für HDR-Bildschirme.
// Läuft nur, wenn eines davon gewünscht ist.
#pragma once
#include "math.slang"
#include "post_types.slang"

float3 to_linear(float3 c) { return select(c <= .04045, c / 12.92, pow(max(c + .055, 0) / 1.055, 2.4)); }
float3 to_srgb(float3 c) { return select(c <= .0031308, c * 12.92, 1.055 * pow(max(c, 1e-6), 1 / 2.4) - .055); }

/// Was jemand mit dieser Schwäche sieht (Viénot 1999, für Blau Brettel 1997 vereinfacht), linear hinein und hinaus
float3 simulate(float3 c, uint kind) {
    if (kind == 1) return float3(.11238 * c.r + .88762 * c.g, .11238 * c.r + .88762 * c.g, .00401 * (c.r - c.g) + c.b);
    if (kind == 2) return float3(.29275 * c.r + .70725 * c.g, .29275 * c.r + .70725 * c.g, -.02234 * (c.r - c.g) + c.b);
    return float3(1.01277 * c.r + .13548 * c.g - .14826 * c.b, -.01243 * c.r + .86812 * c.g + .14431 * c.b,
        .07589 * c.r + .80500 * c.g + .11911 * c.b);
}
/// Den Unterschied, der verloren geht, in Farben verschieben, die noch zu sehen sind
float3 daltonize(float3 c, uint kind, float amount) {
    float3 lost = c - simulate(c, kind);
    float3 to = kind == 3 ? float3(lost.r + .7 * lost.b, lost.g + .7 * lost.b, 0)
                          : float3(0, lost.g + .7 * lost.r, lost.b + .7 * lost.r);
    return max(c + to * amount, 0);
}
/// Rec. 709 nach Rec. 2020
float3 wide(float3 c) {
    return float3(dot(c, float3(.6274, .3293, .0433)), dot(c, float3(.0691, .9195, .0114)),
        dot(c, float3(.0164, .0880, .8956)));
}
/// Helligkeit in Candela je Quadratmeter nach PQ (SMPTE ST 2084)
float3 pq(float3 n) {
    float3 p = pow(saturate(n / 10000), .1593017578125);
    return pow((.8359375 + 18.8515625 * p) / (1 + 18.6875 * p), 78.84375);
}

[shader("compute")] [numthreads(8, 8, 1)]
void display(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    Look* l = pc.look;
    float3 c = max(rw_load(pc.dst, id.xy).rgb, 0);
    if (l->gamma != 1) c = pow(c, 1 / l->gamma);
    if (l->vision != 0 || l->hdr != 0) {
        c = to_linear(c);
        if (l->vision != 0) c = daltonize(c, l->vision, l->vision_strength);
        c = l->hdr == 0 ? to_srgb(c) : l->hdr == 1 ? c * l->paper / 80 : pq(wide(c) * l->paper);
    }
    RW[pc.dst][id.xy] = float4(c, 1);
}

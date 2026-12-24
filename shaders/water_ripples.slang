// Wellenringe um Figuren und Tropfen: gedämpfte Wellengleichung in einem Feld, das mit der Kamera wandert.
#pragma once
#include "noise.slang"
#include "water_types.slang"

/// Eine Störung der Oberfläche. pc.w zeigt in diesem Durchgang auf diese Tropfen
struct Drop {
    float2 pos;
    float size;
    float power;
};
/// Zellen je Seite
static const uint RIPPLES = 512;

/// Höhe jetzt und im Bild davor, außerhalb des Feldes 0
float2 height_at(float2 q) {
    if (any(q < 1) || any(q > float(RIPPLES) - 2)) return 0;
    return T2[pc.src].SampleLevel(S_LINEAR, (q + .5) / float(RIPPLES), 0).xy;
}
/// Höhe eines Nachbarn. Im Stein gilt die eigene Höhe: Die Welle wird zurückgeworfen
float neighbour(int2 p, float2 c, int2 q, float own) {
    if (T2[pc.dir].Load(int3(clamp(p + q, 0, int(RIPPLES) - 1), 0)).x <= 0) return own;
    return height_at(c + float2(q)).x;
}

/// src: Höhen alt, dst: neu, id: Strömung, dir: Untergrund, patch_size: Meter je Zelle
[shader("compute")] [numthreads(8, 8, 1)]
void ripples(uint3 id: SV_DispatchThreadID) {
    int2 p = int2(id.xy);
    int2 o = int2(round(pc.shift));
    float4 fl = T2[pc.id].Load(int3(p, 0));
    float2 c = float2(p) + float2(o) - fl.xy * pc.f->dt / pc.patch_size; // Ringe treiben mit der Strömung
    if (T2[pc.dir].Load(int3(p, 0)).x <= 0) {
        RW[pc.dst][id.xy] = 0;
        return;
    }
    float2 v = height_at(c);
    if (pc.f->dt < 2e-4) { // Dieser Augenblick war schon zu sehen, siehe `Last::passed`
        RW[pc.dst][id.xy] = float4(v, 0, 0);
        return;
    }
    float s = neighbour(p, c, int2(1, 0), v.x) + neighbour(p, c, int2(-1, 0), v.x) + neighbour(p, c, int2(0, 1), v.x)
        + neighbour(p, c, int2(0, -1), v.x);
    float h = (v.x * 2 - v.y + (s - 4 * v.x) * .24) * .986;
    float2 w = (float2(p) + .5) * pc.patch_size + pc.corner;
    Drop* d = (Drop*)pc.w;
    for (uint k = 0; k < pc.count; k++) {
        float2 q = (w - d[k].pos) / d[k].size;
        float r = dot(q, q);
        if (r < 6) h += d[k].power * (1 - r) * exp(-r);
    }
    // Unruhe im Kehrwasser
    h += (vnoise(float3(w * 9, pc.f->time * 7)) - .5) * saturate(fl.z * .5) * min(pc.f->dt * 60, 1) * .0035;
    float2 e = min(float2(p), float2(int(RIPPLES) - 1 - p)) / 24;
    h *= saturate(min(e.x, e.y));
    RW[pc.dst][id.xy] = float4(clamp(h, -.3, .3), v.x, 0, 0);
}

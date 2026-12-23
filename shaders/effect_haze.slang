// Heiße Luft und Druckwellen: Teilchen, die das Bild dahinter verschieben. Erst sammelt ein Bild in halber Größe,
// wohin, dann holt sich jeder Bildpunkt seine Farbe von dort.
#pragma once
#include "effect_draw.slang"

[shader("vertex")]
Look haze_vs(uint vi: SV_VertexID) { return put(vi, true); }
/// Eine Druckwelle ist ein dünner Ring. Wie weit sie verschiebt, hängt davon ab, wie weit dahinter etwas steht: Eine
/// Wand gleich hinter ihr bleibt fast gerade, der Himmel zittert. away: vom Mittelpunkt weg auf dem Bild
float2 wave_ring(float r, float2 away, float tall, float gap, float w) {
    float q = (r - .90) / .05;
    return away * (-q * exp(-q * q)) * min(tall, .5) * .05 * gap / (gap + w * .5);
}
/// xy: Verschiebung in Teilen der Bildhöhe, z: Entfernung, beides mal a
[shader("fragment")]
float4 haze_fs(Look v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy * 2, 0)).x, r = length(v.uv);
    float gap = (z <= 0 ? 1e4 : pc.f->near / z) - v.w;
    // Das Viereck steht gedreht auf dem Bild: Wohin es dort nach außen geht, sagt die Änderung von r
    float2 out_dir = float2(ddx(r), ddy(r));
    if (r > 1 || gap < 0 || other_side(pc.pane, v.pos.xy * 2, v.w)) discard;
    float a = saturate(v.color.a);
    // So hoch ist das Teilchen auf dem Bild
    float tall = v.size / (pixel_size(pc.f) * v.w) * pc.f->res_inv.y * .45;
    float2 way;
    if (v.k.x > L_HAZE + .5) {
        way = wave_ring(r, out_dir / max(length(out_dir), 1e-6), tall, gap, v.w);
    } else {
        float3 p = float3(v.uv * 1.7 + v.k.y * 19, pc.f->time * 2.3 + v.k.y * 7) - float3(0, pc.f->time * 1.9, 0);
        float3 fine = float3(p.xy * 2.7, p.z * 1.6);
        way = float2(vnoise(p) + .5 * vnoise(fine), vnoise(p + 31) + .5 * vnoise(fine + 17)) - .75;
        way *= min(tall, .2) * .06;
        a *= sq(1 - r * r);
    }
    a *= saturate(gap / max(v.k.w, .01));
    return float4(way * a, v.w * a, a);
}
/// lists: Nummern von Bildern: Farbe davor, Biegung, Ziel
[shader("compute")] [numthreads(8, 8, 1)]
void haze_bend(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(id.xy >= f->res)) return;
    float2 uv = (float2(id.xy) + .5) * f->res_inv;
    float4 b = T2[pc.sheet_b].SampleLevel(S_LINEAR, uv, 0);
    if (b.a < .002) return;
    float2 at = uv + b.xy * float2(f->res_inv.x / f->res_inv.y, 1);
    // Was davor steht, wird nicht verschmiert
    float z = T2[pc.depth].SampleLevel(S_POINT, at, 0).x;
    if (z > 0 && f->near / z < b.z / b.a) return;
    RW[pc.flow][id.xy] = float4(T2[pc.sheet_a].SampleLevel(S_LINEAR, at, 0).rgb, 1);
}

// Lichtbündel zeichnen: Das Netz aus glass_beams.slang legt sich als Licht auf das Bild.
// Im Eckenshader immer pc.beams[n + 1] schreiben, nie g = pc.beams + n und dann g[1]: Am zweiten Zugriff über einen
// gerechneten Zeiger stürzt der Übersetzer von Intel ab (Windows, 101.9150).
#pragma once
#include "brdf.slang"
#include "glass_types.slang"
#include "view.slang"

struct BOut {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float3 light: LIGHT;
};
static const uint2 BQ[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };
/// Wie dicht das Gitter an einer Ecke liegt: Querschnitt vorher durch Fläche nachher
float dense(uint2 c) {
    uint2 a = max(c, 1u) - 1, b = min(c + 1, BEAM - 1);
    Beam l = pc.beams[c.y * BEAM + a.x], r = pc.beams[c.y * BEAM + b.x];
    Beam o = pc.beams[a.y * BEAM + c.x], u = pc.beams[b.y * BEAM + c.x];
    if (min(min(l.area, r.area), min(o.area, u.area)) <= 0) return 0;
    float after = length(cross(r.pos - l.pos, u.pos - o.pos)) / float((b.x - a.x) * (b.y - a.y));
    return l.area / max(after, l.area * .02);
}
[shader("vertex")]
BOut beams_vs(uint vi: SV_VertexID) {
    uint q = vi / 6;
    uint2 c = uint2(q % (BEAM - 1), q / (BEAM - 1));
    BOut o;
    o.pos = float4(0, 0, -1, 1);
    o.world = 0;
    o.light = 0;
    uint n = c.y * BEAM + c.x;
    Beam a = pc.beams[n], b = pc.beams[n + 1], d = pc.beams[n + BEAM], e = pc.beams[n + BEAM + 1];
    if (min(min(a.area, b.area), min(d.area, e.area)) <= 0) return o;
    // Zerrissen: Nachbarn gingen verschiedene Wege
    float far = max(length(a.pos - b.pos), length(a.pos - d.pos));
    far = max(far, max(length(e.pos - b.pos), length(e.pos - d.pos)));
    if (far > sqrt(a.area) * 14) return o;
    uint2 k = c + BQ[vi % 6];
    Beam v = pc.beams[k.y * BEAM + k.x];
    o.world = v.pos;
    o.light = v.light * dense(k);
    o.pos = mul(pc.f->vp, float4(v.pos, 1));
    return o;
}
[shader("fragment")]
float4 beams_fs(BOut v): SV_Target {
    Frame* f = pc.f;
    int3 px = int3(int2(v.pos.xy), 0);
    float z = T2[pc.s->depth].Load(px).x;
    float2 uv = v.pos.xy * f->res_inv;
    float3 p = world_of(f, uv, z);
    float near = 1 - smoothstep(.01, .03 + abs(pc.size) * .1, length(p - v.world));
    float4 m = T2[pc.s->material].Load(px);
    float3 alb = T2[pc.s->albedo].Load(px).rgb * (1 - m.y);
    float at = pow(saturate(f->near / max(z, 1e-7) / f->fog_far), 1 / 2.2);
    float fog = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(uv, at), 0).a;
    float3 c = alb * v.light / PI;
    c *= min(1, 30 / f->exposure / max(lum(c), 1e-6)) * near * fog;
    if (z <= 0) c = 0;
    return float4(select(isfinite(c), c, float3(0)), 0);
}

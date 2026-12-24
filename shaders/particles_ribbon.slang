// Leuchtende Bänder: Klingenspur, Blitz, Druckring, Warnkreis und die stehende Kante des Rings.
#pragma once
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#include "particles_types.slang"
#ifdef OWN
#include "own_band.slang"
#endif

struct Band {
    float3 pos;
    float kind;
    float4 color;
    float2 uv;
    float seed;
    uint own; // Zeile eines Shaders des Spiels in Frame::own, 0 = keiner
};
struct B {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float kind: KIND;
    [[vk::location(3)]] float w: W;
    [[vk::location(4)]] float seed: SEED;
#ifdef OWN
    [[vk::location(5)]] float3 at: PLACE; // in der Welt
    [[vk::location(6)]] nointerpolation uint own: MINE;
#endif
};
[shader("vertex")]
B ribbons_vs(uint vi: SV_VertexID) {
    Band a = ((Band*)pc.p)[vi];
    B o;
    o.pos = mul(pc.f->vp, float4(a.pos, 1));
    o.uv = a.uv;
    o.color = a.color;
    o.kind = a.kind;
    o.w = o.pos.w;
    o.seed = a.seed;
#ifdef OWN
    o.at = a.pos;
    o.own = a.own;
#endif
    return o;
}
[shader("fragment")]
Over ribbons_fs(B v) {
    Frame* f = pc.f;
    if (other_side(pc.pane, v.pos.xy, v.w)) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : f->near / z, a = 0, x = v.uv.x, y = v.uv.y, t = f->time;
    float3 c = v.color.rgb;
#ifdef OWN
    float4 h = v.own != 0 ? f->own[v.own] : float4(0);
    if (h.x > 0) {
        float4 q = own_band(h, v.uv, v.seed, v.kind, v.color, v.at, sd - v.w);
        return over(f, q * (v.kind > 1.5 ? smoothstep(.6, 3.2, v.w) : 1));
    }
#endif
    if (v.kind < .5) {
        // Klinge: außen scharf und heiß, nach innen und mit dem Alter zerfasert
        float n = fbm3(float3(v.seed * 2.2, y * 3.4 - t * 1.4, t * 1.8), 4), kante = pow(y, 2.2);
        float rest = kante * 1.25 + n * .9 - .62 - x * 1.25;
        a = smoothstep(0, .45, rest) * (1 - x) * smoothstep(1, .985, y);
        float heiss = smoothstep(.80, .97, y) * pow(1 - x, 4);
        c = lerp(c, lum(c) * 1.6 + c, heiss);
        a = max(a, heiss * smoothstep(1, .985, y));
        a *= saturate((sd - v.w) * 6 + .3);
    } else if (v.kind < 1.5) {
        float k = abs(y);
        float kern = smoothstep(.20, .10, k), schein = exp(-k * k * 9) * .16;
        a = kern + schein;
        c = lerp(c, lum(c).xxx * 1.4 + c * .6, kern);
        a *= smoothstep(1, .7, k) + kern;
        if (sd < v.w - .05) discard;
    } else if (v.kind < 2.5) {
        float n = fbm3(float3(v.seed * .9, y * 1.6 + x * 3, t * 1.5), 3);
        a = pow(y, 3.0) * smoothstep(.15, .75, n + y * .35) + .25 * smoothstep(.90, .99, y);
        a *= saturate((sd - v.w + .25) * 5);
    } else if (v.kind < 3.5) {
        // Warnkreis: fester Rand, die Füllung wächst bis zum Einschlag
        float n = vnoise(float3(cos(v.seed) * y * 5, sin(v.seed) * y * 5, t * 1.2));
        float rand = smoothstep(.93, .97, y) * smoothstep(1, .985, y);
        float front = smoothstep(.10, 0, abs(y - x)) * step(y, x + .1);
        a = rand * .9 + front * .55 + step(y, x) * (.07 + .16 * n * n) + .03;
        a *= saturate((sd - v.w + .25) * 5);
    } else if (v.kind > 4.5) {
        // Ideallinie: Pfeile auf dem Boden, in der Ferne ein ruhiges Band
        float px = fwidth(x) + 1e-4, p = frac((x + abs(y) * .55) / 2.4) * 2.4;
        float pfeil = smoothstep(0, max(.10, px), p) * smoothstep(1.75, 1.75 - max(.10, px), p);
        a = lerp(pfeil, .7, smoothstep(.5, 1.6, px)) * smoothstep(1, .72, abs(y)) * .62;
        a *= saturate((sd - v.w + .3) * 5);
    } else {
        float n = fbm3(float3(v.seed * 1.1, y * 2.2 - t * 3, t), 3);
        a = pow(1 - y, 4.5) * smoothstep(.25, .8, n + .3 * (1 - y)) * .8;
        a *= saturate((sd - v.w) * 4 + .2);
    }
    // Bodenringe blenden dicht vor der Kamera aus, sonst schneidet die nahe Ebene eine gerade Kante hinein
    if (v.kind > 1.5) a *= smoothstep(.6, 3.2, v.w);
    a = saturate(a) * v.color.a;
    // Ein Band auf hellem Beton muss decken, sonst sähe es dort niemand
    return over(f, float4(c * a, v.kind > 4.5 ? a * .85 : 0));
}

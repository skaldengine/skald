// Gischt zeichnen: Tropfen als Striche in Flugrichtung, Schwaden als weiche, drehende Flecken.
#pragma once
#include "ambient.slang"
#include "mask.slang"
#include "noise.slang"
#include "pane_side.slang"
#include "river_types.slang"

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float2 k: KIND;
    [[vk::location(3)]] float w: W;
};
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

[shader("vertex")]
V spray_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Spray s = pc.spray[vi / 6];
    V o;
    o.pos = float4(0, 0, -1, 1);
    o.uv = 0;
    o.color = 0;
    o.k = 0;
    o.w = 1;
    if (s.life <= 0) return o;
    float2 q = Q[vi % 6];
    float3 v = f->cam - s.pos;
    float d = length(v);
    v /= d;
    float3 up = float3(f->view[1].xyz), rt = float3(f->view[0].xyz);
    float a, size = s.size;
    float ph = pow(saturate(dot(-v, f->sun_dir)), 6);
    if (s.kind > .5) {
        size *= 1 + s.age * 1.9;
        float w = s.seed * 6.28 + s.age * (s.seed - .5);
        float2 c = float2(cos(w), sin(w));
        q = float2(q.x * c.x - q.y * c.y, q.x * c.y + q.y * c.x);
        a = .055 * smoothstep(0, .25, s.age) * smoothstep(0, .9, s.life) / (1 + s.age * .7) * smoothstep(.4, 2, d);
        o.color.rgb = ambient_foam(f, s.pos, normalize(f->cam - s.pos)) * .95 + f->sun_color * s.sun * (.10 + .30 * ph);
    } else {
        // Kleiner als ein Bildpunkt: nicht kleiner zeichnen, sondern durchsichtiger
        float px = size / (pixel_size(f) * d);
        size *= min(1, 2.2 / px);
        px = min(px, 2.2);
        float l = length(s.vel);
        a = saturate(px / 1.0) * .85;
        size *= max(1, 1.0 / max(px, .01));
        a *= smoothstep(.6, 2.2, d) * smoothstep(0, .1, s.life);
        float3 dir = s.vel / max(l, .01);
        float3 sd = cross(dir, v);
        if (dot(sd, sd) > 1e-5) {
            rt = normalize(sd);
            up = dir * (1 + l * .006 / size);
        }
        o.color.rgb = ambient_foam(f, s.pos, normalize(f->cam - s.pos)) * 1.1 + f->sun_color * s.sun * (.14 + .30 * ph);
    }
    o.pos = mul(f->vp, float4(s.pos + (rt * q.x + up * q.y) * size, 1));
    o.uv = Q[vi % 6];
    o.w = o.pos.w;
    o.color.a = a;
    o.k = float2(s.kind, s.seed);
    return o;
}

/// a: Tiefe des Bildes, b: siehe pane_side.slang
[shader("fragment")]
Over spray_fs(V v) {
    Frame* f = pc.f;
    float r = length(v.uv);
    if (r > 1 || other_side(pc.b, v.pos.xy, v.w)) discard;
    float z = T2[pc.a].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : f->near / z;
    float a;
    if (v.k.x > .5) {
        float n = fbm3(float3(v.uv * 1.5 + v.k.y * 40, f->time * .35 + v.k.y * 9), 3);
        a = smoothstep(1, .15, r) * smoothstep(.22, .75, n + .28 * (1 - r));
        a *= saturate((sd - v.w) * 2.2);
    } else {
        a = smoothstep(1, .25, r);
        if (sd < v.w) discard;
    }
    a = saturate(a * v.color.a);
    return over(f, float4(v.color.rgb * a, a));
}

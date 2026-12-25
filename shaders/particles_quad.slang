// Schneeflocken als Vierecke zur Kamera. Sie entstehen allein aus der Zeit. Andere Teilchen: effects.slang
#pragma once
#include "ambient.slang"
#include "lights.slang"
#include "mask.slang"
#include "math.slang"
#include "noise.slang"
#include "particles_types.slang"

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float2 k: KIND;
    [[vk::location(3)]] float w: W;
    [[vk::location(4)]] float3 light: LIGHT;
};
static const float2 Q[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

float3 light_at(Frame* f, float3 p) {
    float3 c = ambient_mean(f, p) * .9 + f->sun_color * .10;
    Cell cell = cell_at(f, p);
    for (uint k = 0; k < min(cell.n, 10u); k++) {
        Entry e = f->lamps->entries[cell.at + k];
        Light l = f->lights[e.light & 0xffff];
        if ((l.flags & LF_KEYED) != 0) continue;
        float3 q = p - l.pos;
        float d2 = dot(q, q);
        c += l.color * beam(l, q / sqrt(max(d2, 1e-6)), .2) * fade_out(d2, l.range) * e.weight
            / (d2 + l.radius * l.radius + .2) * .22;
    }
    return c;
}
/// Licht aus dem Nebel: kennt den Schatten der Sonne und farbiges Glas. Im klarsten Wetter gibt es keinen.
/// Heller als ohne Schatten wird es nie: Nebel leuchtet gegen die Sonne auf, dichter Staub nicht. Ganz dunkel auch
/// nicht, sonst verschwindet der Staub eines Einschlags in einer Höhle
float3 lit(Frame* f, float4 pos, float3 p) {
    float3 all = light_at(f, p);
    float3 u = float3(pos.xy / pos.w * .5 + .5, pow(saturate(pos.w / f->fog_far), 1 / 2.2));
    if (pos.w < f->fog_far && pos.w > 0) {
        float4 c = T3[pc.fog].SampleLevel(S_LINEAR, saturate(u), 0);
        float3 l = c.rgb / max(c.a, 3e-5) * 2.5;
        if (c.a > 3e-5) return max(l * min(1, lum(all) / max(lum(l), 1e-6)), all * .3);
    }
    return all;
}
V quad(Frame* f, float3 p, float3 vel, float size, float2 q, float stretch) {
    float3 v = f->cam - p;
    float d = length(v);
    v /= d;
    float3 up = float3(f->view[1].xyz), rt = float3(f->view[0].xyz);
    float l = length(vel);
    if (stretch > 0 && l > .01) {
        float3 dir = vel / l;
        float3 s = cross(dir, v);
        if (dot(s, s) > 1e-5) {
            rt = normalize(s);
            up = dir * (1 + l * stretch / size);
        }
    }
    V o;
    o.pos = mul(f->vp, float4(p + (rt * q.x + up * q.y) * size, 1));
    o.uv = q;
    o.w = o.pos.w;
    o.color = 1;
    o.k = 0;
    o.light = 1;
    return o;
}
[shader("vertex")]
V flakes_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    uint n = vi / 6;
    uint s = pcg(n * 7919 + 13);
    float3 r = float3(rnd(s), rnd(s), rnd(s));
    float sz = rnd(s), ph = rnd(s) * 6.28;
    float near = n % 5 == 0 ? .30 : 1;
    float3 box = float3(22, 11, 22) * near;
    float t = f->time;
    float2 way = f->air->drift * float2(.5625, .6252);
    float3 p = r * box + float3(way.x, -(.55 + .45 * sz) * t, way.y);
    p.xz += .16 * float2(sin(t * 1.1 + ph), cos(t * .9 + ph * 1.7));
    p = f->cam + (frac((p - f->cam) / box) - .5) * box;
    float d = length(p - f->cam);
    float size = lerp(.0022, .0062, sz * sz);
    float px = size / (pixel_size(f) * d);
    float fade = saturate(px / 1.1);
    size *= max(1, 1.1 / max(px, .01));
    V o = quad(f, p, float3(f->wind * .9, -.8, f->wind * .4), size, Q[vi % 6], .006);
    fade *= smoothstep(.0, .5, d - .25) * smoothstep(box.x * .5, box.x * .36, d) * f->snowfall;
    if (hash1(float(n) * .37) > f->snowfall) fade = 0;
    o.color = float4(lit(f, o.pos, p) * .85, fade * .85);
    o.k = float2(0, 0);
    return o;
}
/// k.x: noch nur Schneeflocken
[shader("fragment")]
Over fs(V v) {
    Frame* f = pc.f;
    float r = length(v.uv);
    if (r > 1 || other_side(pc.pane, v.pos.xy, v.w)) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : f->near / z;
    if (sd < v.w) discard;
    float a = saturate(smoothstep(1, .35, r) * v.color.a);
    return over(f, float4(v.color.rgb * v.light * a, a));
}

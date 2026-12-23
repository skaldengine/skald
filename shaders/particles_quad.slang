// Teilchen als Vierecke zur Kamera: Schneeflocken entstehen allein aus der Zeit, alle anderen kommen vom Programm.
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
    float3 p = r * box + float3(f->wind * .9 * t, -(.55 + .45 * sz) * t, f->wind * .4 * t);
    p.xz += .16 * float2(sin(t * 1.1 + ph), cos(t * .9 + ph * 1.7));
    p = f->cam + (frac((p - f->cam) / box) - .5) * box;
    float d = length(p - f->cam);
    float size = lerp(.0022, .0062, sz * sz);
    float px = size * f->lod_px / d * 2;
    float fade = saturate(px / 1.1);
    size *= max(1, 1.1 / max(px, .01));
    V o = quad(f, p, float3(f->wind * .9, -.8, f->wind * .4), size, Q[vi % 6], .006);
    fade *= smoothstep(.0, .5, d - .25) * smoothstep(box.x * .5, box.x * .36, d) * f->snowfall;
    if (hash1(float(n) * .37) > f->snowfall) fade = 0;
    o.color = float4(lit(f, o.pos, p) * .85, fade * .85);
    o.k = float2(0, 0);
    return o;
}
[shader("vertex")]
V particles_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Particle a = pc.p[vi / 6];
    float2 eck = Q[vi % 6];
    if (a.kind == 4) eck = float2(eck.x * .8, eck.y * 1.5 + .8);
    V o = quad(f, a.pos, a.vel, a.size, eck, a.kind == 1 || a.kind == 3 ? .022 : a.kind == 5 ? .012 : 0);
    o.color = a.color;
    if (a.kind == 0 || a.kind == 2 || a.kind == 5) o.light = lit(f, o.pos, a.pos);
    o.uv = Q[vi % 6];
    o.k = float2(a.kind, frac(a.size * 977 + float(vi / 6) * .377));
    return o;
}

[shader("fragment")]
Over fs(V v) {
    Frame* f = pc.f;
    float r = length(v.uv);
    if (r > 1 || other_side(v.pos.xy, v.w)) discard;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float sd = z <= 0 ? 1e4 : f->near / z;
    float a;
    if (v.k.x == 0 && v.k.y > 0) {
        // Schwade: der Rand franst aus, innen Knäuel statt einer glatten Kugel
        float n = fbm3(float3(v.uv * 1.7 + v.k.y * 40, f->time * .5), 4);
        float g = fbm3(float3(v.uv * .9 - v.k.y * 23, f->time * .3 + 7), 3);
        a = smoothstep(1, .12, r + 1.1 * (g - .5)) * smoothstep(1, .72, r) * smoothstep(.12, .8, n + .32 * (1 - r))
            * 1.35;
        a *= saturate((sd - v.w) * 5) * smoothstep(.3, 1.6, v.w);
    } else if (v.k.x == 4) {
        // Flamme: Zungen, die nach oben schmaler werden und von oben her aufreißen
        float2 u = v.uv;
        float h = u.y * .5 + .5, s0 = v.k.y * 40;
        u.x += (vnoise(float3(s0, h * 1.8 - f->time * 2.6, 3)) - .5) * .9 * h;
        float n = fbm3(float3(u.x * 1.9 + s0, h * 1.7 - f->time * 2.4, f->time * .7 + s0), 4);
        float form = abs(u.x) * lerp(1.25, 3.2, h) + sq(max(h - .1, 0)) * .85 + smoothstep(.16, 0, h) * .8;
        float hitze = saturate(n * 1.55 + .42 - form - (1 - v.color.a) * .7);
        a = smoothstep(.02, .42, hitze) * saturate((sd - v.w) * 4 + .15) * smoothstep(.8, 2.8, v.w);
        float3 c = v.color.rgb * (.10 + 1.25 * hitze * hitze);
        c = lerp(c, lum(c) * .9 + c * .6, smoothstep(.55, .95, hitze) * .6);
        return over(f, float4(c * a, a * .25));
    } else {
        a = smoothstep(1, .35, r);
        if (v.k.x == 5) a *= .7;
        if (sd < v.w) discard;
    }
    a = saturate(a * v.color.a);
    bool add = v.k.x == 1 || v.k.x == 3;
    if (add) a = pow(a, 1.5);
    return over(f, float4(v.color.rgb * v.light * a, add ? 0 : a));
}

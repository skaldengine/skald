#pragma once
#include "cluster_grow.slang"
#include "ground_maps.slang"
#include "land_types.slang"
#include "math.slang"
#include "noise.slang"
#include "wind_way.slang"
#ifdef OWN
#include "own_move.slang"
#endif

float3 wind(Scene f, float3 w, float amount, float t) {
    if (amount <= 0) return 0;
    w -= f.origin;
    float g = vnoise(float3(w.xz * .22 - t * float2(.9, .35), t * .25)) * 2 - .35;
    float b = air(f).gust > 0 ? air(f).gust * (vnoise(float3((w.xz - air(f).drift * 1.6) * .045, 7)) * 2.4 - .5) : 0;
    float s = sin(t * 2.3 + w.x * 1.7 + w.z * 1.1) * .35 + sin(t * 5.1 + w.x * 4.1 + w.y * 3.3) * .16;
    return WIND_WAY * (g + s + b) * amount * f.wind;
}

static const float2 SWAY_ENDS = float2(-.55, 1.95);
float sway_most(Scene f, float tall) { return min(tall * .012, .16) * f.wind; }
float3 sway_by(Scene f, float3 w, float3 at, float tall, float gust, float beat) {
    float by = gust * 1.6 - .1 + beat * .45;
    return SWAY_WAY * by * sq(saturate((w.y - f.origin.y - at.y) / tall)) * sway_most(f, tall);
}
float3 sway(Scene f, float3 w, float3 at, float tall, float variation, float t) {
    at -= f.origin;
    float gust = vnoise(float3(at.xz * .06 - t * float2(.35, .14), t * .12));
    return sway_by(f, w, at, tall, gust, sin(t * (6.5 / sqrt(tall)) + variation * 40));
}

float3 yield(Scene f, float3 w, float amount, float t, float back) {
    float3 o = 0;
    if (amount <= 0) return o;
    for (uint n = 0; n < f.treads_n; n++) {
        Tread q = f.treads[n];
        float3 d = w - (q.pos - q.vel * back);
        float l = length(d.xz) + 1e-3;
        if (l >= q.radius) continue;
        float k = sq(1 - l / q.radius);
        if (q.gust > 0) {
            float h = saturate(1 - max(-d.y, 0) / 22);
            float z = sin(t * 17 + w.x * 2.3 + w.z * 3.1) * .5 + .7;
            o += (normalize(float3(d.x, 0, d.z) / l + q.vel * .04 + 1e-4) + float3(0, -.35, 0)) * k * h * q.gust * z
                * min(amount * 1.6, .24);
        } else {
            k = 1 - sq(l / q.radius);
            o += float3(d.x / l, -.55, d.z / l) * k * saturate(1.6 - abs(d.y - .3)) * min(amount * 7, .34 * q.radius);
        }
    }
    float l = length(o);
    return l > .24 ? o * (.24 / l) : o;
}

float snow_lift(Scene f, float3 w, float d) {
    float2 q = w.xz - f.origin.xz;
    float waft = vnoise(float3(q * .35, 5)) * .6 + vnoise(float3(q * 1.3, 8)) * .3 + .45;
    return min(air(f).snow_depth, .4) * waft * saturate(1 - d * 14);
}

void blow(Scene f, InstanceView i, uint color, float time, inout float3 w, inout float3 wp) {
    if ((i.flags & I_WIND) != 0) {
        float k = float(color >> 24) / 255, px = f.wind * f.lod_px / max(length(w - f.cam), f.near);
        float tall = mesh(f, i.mesh).sphere.w * 2 * i.scale, far = saturate(k * px - .5);
        if (tall > 2.5 && px * tall * .012 > .5) {
            float3 at = float3(i.m0.w, i.m1.w, i.m2.w);
            float v = i.variation;
            float3 now = sway(f, w, at, tall, v, time), old = sway(f, wp, at, tall, v, time - f.dt);
            w += now;
            wp += old;
        }
        if (far > 0) {
            w += wind(f, w, k * far, time);
            wp += wind(f, wp, k * far, time - f.dt);
        }
        float4 all = after(f.treads, f.treads_n);
        if (k > 0 && sq(w.x - all.x) + sq(w.z - all.z) < sq(all.w)) {
            w += yield(f, w, k, time, 0);
            wp += yield(f, wp, k, time - f.dt, f.dt);
        }
    }
}

void place(Scene f, InstanceView i, float3 p, float3 pp, uint color, out float3 w, out float3 wp) {
    float time = f.time;
    w = xform(i.m0, i.m1, i.m2, p);
    wp = xform(i.p0, i.p1, i.p2, pp);
    blow(f, i, color, time, w, wp);
    if ((i.flags & I_TERRAIN) != 0) {
        float d = trail(f, w.xz).x;
        if (air(f).snow_depth > 0 && (i.flags & I_LAND) == 0) {
            float up = snow_lift(f, w, d);
            w.y += up;
            wp.y += up;
        }
        w.y -= d;
        wp.y -= d;
    }
}

float3 in_front(Scene f, InstanceView i, uint part, float3 w) {
    if ((i.flags & I_STICKER) == 0 || (f.materials[i.materials[part]].flags & M_STICKER) == 0) return w;
    float3 to = f.cam - w;
    float far = max(length(to), 1e-4), by = clamp(far * 1.5 / (f.lod_px * i.lod_bias), .002, STICKER_MOST);
    return w + to * min(by / far, .3);
}

void corner(Scene f, InstanceView i, MeshView m, Slab s, uint k, float3 p, uint color, out float3 w, out float3 wp) {
    float3 pp = p;
    if (given(i.skinned)) {
        uint vi = figure_vertex(m, s.c, k);
        p = i.skinned[vi].pos;
        pp = i.skinned[vi].prev;
    }
    if ((i.flags & I_LAND) != 0) land_corner(f, i, m.verts[figure_vertex(m, s.c, k)].uv.x, p, pp);
    place(f, i, p, pp, color, w, wp);
#ifdef OWN
    own_corner(f, i, m, s, k, w, wp);
#endif
}

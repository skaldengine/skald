#pragma once
#include "ambient.slang"
#include "cloud_shade.slang"
#include "fog_beyond.slang"
#include "haze.slang"
#include "lights.slang"
#include "math.slang"
#include "mist_shape.slang"
#include "noise.slang"
#include "rays.slang"
#include "sky.slang"

static const uint MIST_STEPS = 6;

bool foggy(Frame* f) { return f->fog_density > 0 || f->mists_n > 0; }
float4 in_front(float4 a, float4 b) { return float4(a.rgb + a.a * b.rgb, a.a * b.a); }

float4 fog_whole(Frame* f, float y, float3 d, float t, bool sky, float4 near, float4 far) {
    if (sky) return in_front(lerp(float4(0, 0, 0, 1), near, f->fog_sky), far);
    float fade = f->fog_fade > 0 ? smoothstep(.15, 1, t / f->fog_fade) : 0;
    float3 heaven = 0;
    if (fade > 0) heaven = sky_map(f, normalize(float3(d.x, max(d.y, .01), d.z)), 0) * f->sky_look;
    near.rgb = lerp(near.rgb, heaven * (1 - near.a), fade);
    float4 c = in_front(near, far);
    float k = (f->air->on & AIR_SKY) != 0 ? 0 : 1 - exp(-haze_from(f, y, d, t));
    if (k <= 0) return c;
    float3 air = sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8 * f->sky_look;
    return in_front(float4(lerp(lerp(air, f->fog_color, f->fog_own), heaven, fade) * k, 1 - k), c);
}
float4 fog_seen(Frame* f, float2 uv, float z) {
    uint w, h, n;
    T3[f->fog_tex].GetDimensions(w, h, n);
    float s = pow(saturate(z / f->fog_far), 1 / 2.2) - .5 / n;
    return T3[f->fog_tex].SampleLevel(S_LINEAR, float3(uv, s), 0);
}
float3 cleared(Frame* f, float3 p, float3 c) {
    if (!foggy(f)) return c;
    float4 q = mul(f->vp_prev, float4(p, 1));
    float3 d = p - f->cam_prev;
    float t = max(length(d), 1e-4);
    d /= t;
    float4 far = fog_from(f, f->cam_prev, d, f->fog_far, t);
    float4 v = fog_whole(f, f->cam_prev.y, d, t, false, fog_seen(f, q.xy / q.w * .5 + .5, q.w), far);
    return max(c - v.rgb, 0) / max(v.a, .1);
}

float below(float y, float H) { return y <= 0 ? y : H * (1 - exp(-y / H)); }
float low_way(Frame* f, float y, float rise, float way) {
    float H = f->fog_height, e = y + rise * way;
    if (abs(e - y) < .01 * H) return exp(-max(y + e, 0) * .5 / H) * way;
    return (below(e, H) - below(y, H)) / (e - y) * way;
}
uint mists_on(Frame* f, float3 o, float3 d, float t, out float a, out float b) {
    uint got = 0;
    a = t;
    b = 0;
    for (uint k = 0; k < min(f->mists_n, 32u); k++) {
        Mist m = f->mists[k];
        float3 q = mist_local(m, o), v = float3(dot(d, m.x), dot(d, m.y), dot(d, m.z));
        v = select(abs(v) < 1e-6, float3(1e-6), v);
        float3 x = (-1 - q) / v, y = (1 - q) / v, lo = min(x, y), hi = max(x, y);
        float from = max(max(lo.x, lo.y), max(lo.z, 0)), to = min(min(hi.x, hi.y), min(hi.z, t));
        if (from >= to) continue;
        got |= 1u << k;
        a = min(a, from);
        b = max(b, to);
    }
    return got;
}
float4 fog_near(Frame* f, float3 o, float3 d, float t, inout uint s, out float at) {
    float a, b, sum = 0, j = rnd(s);
    uint got = mists_on(f, o, d, t, a, b), n = got != 0 ? MIST_STEPS + 2 : 1;
    float4 r = float4(0, 0, 0, 1);
    at = 0;
    for (uint i = 0; i < n && r.a > .004; i++) {
        float from = 0, to = t;
        bool mist = got != 0 && i > 0 && i <= MIST_STEPS;
        if (mist) {
            from = lerp(a, b, float(i - 1) / MIST_STEPS);
            to = lerp(a, b, float(i) / MIST_STEPS);
        } else if (got != 0) {
            from = i == 0 ? 0 : b;
            to = i == 0 ? a : t;
        }
        float way = to - from;
        if (way <= 0) continue;
        float4 od = f->fog_density * (low_way(f, o.y + d.y * from, d.y, way) * 1.12 + .10 * way);
        if (mist) {
            float3 p = o + d * lerp(from, to, j);
            for (uint left = got; left != 0; left &= left - 1) {
                Mist m = f->mists[firstbitlow(left)];
                od += float4(m.color, 1) * mist_at(f, m, p, p - f->origin) * way;
            }
        }
        float gone = 1 - exp(-od.a);
        float3 c = od.rgb * (r.a * gone / max(od.a, 1e-7));
        r = float4(r.rgb + c, r.a * (1 - gone));
        sum += lum(c);
        if (rnd(s) * sum < lum(c)) at = from + way * saturate(-log(1 - rnd(s) * gone) / max(od.a, 1e-7));
    }
    return r;
}
float3 lamp_in_fog(Frame* f, float3 p, float3 d, float wide, inout uint s, out float3 dir, out float free) {
    Draw lots = Draw(cell_at(f, p), 8, rnd(s));
    float3 won = 0;
    float sum = 0, w;
    uint id;
    dir = 0;
    free = 0;
    while (lots.next(f->lamps, id, w)) {
        Light l = f->lights[id];
        Ray2Lamp r = to_lamp(l, p, float2(rnd(s), rnd(s)));
        float3 c = r.e * (sq(r.dist) / (sq(r.dist) + sq(wide)) * l.fog * (hg(dot(d, r.dir), .45) + .03) * w);
        float g = lum(c);
        if (g <= 0) continue;
        sum += g;
        if (rnd(s) * sum >= g) continue;
        won = c / g;
        dir = r.dir;
        free = free_way(l, r.dist);
    }
    return won * sum;
}
float3 light_in_fog(Frame* f, float3 p, float3 d, float way, inout uint s) {
    float3 c = ambient_fog(f, p), dir = f->sun_dir, e = 0;
    float clear = cloud_shade(f, p), far = (f->air->on & AIR_SKY) != 0 ? 4000 : 120;
    if (sunny(f, clear)) e = f->sun_color * clear * sun_in_fog(f, dot(d, dir));
    if (f->lamps->count > 0) {
        float3 to;
        float free, a = lum(e);
        float3 l = lamp_in_fog(f, p, d, max(way * .06, .3), s, to, free);
        float both = a + lum(l);
        if (rnd(s) * both < a)
            e *= both / a;
        else if (both > a) {
            e = l * (both / (both - a));
            dir = to;
            far = free;
        }
    }
    if (lum(e) > lum(c) * .02 && far > .05 && shadowed(f, p, dir, .01, far, 1)) e = 0;
    c += min(e, 40 / f->exposure);
    return c * lerp(float3(1), f->air->sand_color, saturate(f->air->sand * 1.5));
}
float3 in_fog(Frame* f, float3 o, float3 d, float t, bool sky, float3 c, inout uint s) {
    if (!foggy(f)) return c;
    float way = sky ? f->fog_far : min(t, f->fog_far), at;
    float4 near = fog_near(f, o, d, way, s, at);
    near = near.a < .998 ? float4(near.rgb * light_in_fog(f, o + d * at, d, way, s), near.a) : float4(0, 0, 0, 1);
    float4 v = fog_whole(f, o.y, d, t, sky, near, fog_from(f, o, d, f->fog_far, sky ? 9000 : t));
    return c * v.a + v.rgb;
}

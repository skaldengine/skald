#pragma once
#include "ambient.slang"
#include "brdf.slang"
#include "cloud_shade.slang"
#include "mask.slang"
#include "raster_air.slang"
#include "raster_mirror.slang"
#include "raster_water_face.slang"
#include "sky.slang"
#include "sun_shadow.slang"
#include "view.slang"

struct Seen {
    float3 d, p, n;
    float dist, way, down, foam;
    uint pool;
    bool wet, under;
};

[shader("vertex")]
float4 paint_vs(uint vi: SV_VertexID): SV_Position {
    return PLACED(float4(lerp(pc.frame.xy, pc.frame.zw, float2(QUAD[vi % CORNERS])), 0, 1));
}

Seen seen_at(Scene f, int2 px, float2 uv) {
    Seen s;
    float4 face = face_at(px);
    s.wet = face.w > .5;
    s.under = pc.eye_pool != NONE;
    s.pool = s.under ? pc.eye_pool : uint(face.w + .5) - 1;
    s.d = ray_dir(f, uv);
    s.n = float3(0, 1, 0);
    s.dist = s.foam = 0;
    float cosine = max(dot(s.d, -float3(f.view[2].xyz)), 1e-3), bed = front_at(px);
    s.way = min(bed > 0 ? f.near / bed / cosine : 1e4, 1e4);
    if (s.wet) {
        s.dist = f.near / water_front(px) / cosine;
        s.n = oct_dec(face.xy);
        s.foam = face.z;
    }
    s.p = f.cam + s.d * s.dist;
    s.way = s.under ? min(s.way, s.wet ? s.dist : 1e4) : max(s.way - s.dist, 0);
    s.down = s.under ? 1 : s.way * abs(s.d.y);
    return s;
}
float3 swallowed(Pool w, Seen s) {
    return exp(-w.absorb * (s.under ? s.way : s.way + s.down * .7));
}
float biggest(float3 c) { return max(c.x, max(c.y, c.z)); }

[shader("fragment")]
Over tint_fs(float4 pos: SV_Position) {
    Scene f = scene(pc.f);
    Seen s = seen_at(f, int2(pos.xy), pos.xy * f.res_inv);
    if (!s.wet && !s.under) discard;
    float3 t = swallowed(pool_at(s.pool), s);
    Over o;
    o.color = float4(lerp(float3(1), t / max(biggest(t), 1e-6), smoothstep(0, .035, s.down)), 1);
    o.mask = 1;
    return o;
}

float3 reflected(Scene f, Seen s, Pool w, uint2 px) {
    float far = smoothstep(10, 200, s.dist), rough = .06 + (.12 + .3 * far) * saturate(w.waves);
    float3 q = reflect(s.d, s.n);
    if (q.y < .01) q = normalize(float3(q.x, .01 + abs(q.y) * .2, q.z));
    float3 c = sky_map(f, q, clamp(log2(max(sq(rough), 1e-3) * 90), 0, 6)) * (1 - indoor_at(f, s.p));
    if (pc.mirror == 0) return c;
    float4 m = mirror_at(f, s.p, normalize(lerp(s.n, float3(0, 1, 0), .5)), min(rough, .2), px);
    return lerp(c, m.rgb, m.a);
}
float glint(float3 n, float3 v, float3 l, float a) {
    float3 h = normalize(v + l);
    float nl = saturate(dot(n, l)), nv = max(dot(n, v), .02);
    return nl * d_ggx(saturate(dot(n, h)), a) * v_smith(nv, nl, a) * (.02 + .98 * pow(1 - saturate(dot(v, h)), 5));
}

[shader("fragment")]
Over paint_fs(float4 pos: SV_Position) {
    Scene f = scene(pc.f);
    int2 px = int2(pos.xy);
    float2 uv = pos.xy * f.res_inv;
    Seen s = seen_at(f, px, uv);
    if (!s.wet && !s.under) discard;
    Pool w = pool_at(s.pool);
    float3 v = -s.d, t = swallowed(w, s), sky = ambient_down(f, s.p);
    float murk = exp(-w.murk * (s.under ? s.way : s.way + s.down * .7)), keep = biggest(t) * murk;
    float3 sun = f.sun_color * (sun_shadow(f, s.p, float3(0, 1, 0), pos.xy) * cloud_shade(f, s.p));
    float along = pow(saturate(dot(s.d, f.sun_dir)), 4);
    float3 c = w.color * (sun * (.18 + .48 * along) + sky) * (.4 + .6 * t) * (1 - murk);
    if (!s.under) {
        if (dot(s.n, v) < .03) s.n = normalize(s.n + v * (.03 - dot(s.n, v)));
        float bent = .02 + .98 * pow(1 - saturate(dot(s.n, v)), 5), cover = s.foam * .88;
        c = lerp(c, reflected(f, s, w, uint2(px)), bent);
        c += min(sun * glint(s.n, v, f.sun_dir, .045 + .1 * smoothstep(5, 120, s.dist)), 45 / max(f.exposure, 1e-3));
        float3 white = float3(.7, .77, .79) * (sun * (saturate(dot(s.n, f.sun_dir)) * .7 + .3) / PI + sky);
        c = lerp(c, white, cover);
        float edge = smoothstep(0, .035, s.down);
        c *= edge;
        keep = lerp(1, keep * (1 - bent) * (1 - cover), edge);
    }
    float full = max(1 - keep, 1e-3);
    if (!s.under) c = through_air(f, uv, c / full, s.d, s.dist, false) * full;
    Over o;
    o.color = float4(select(c >= 0, min(c, F16_MOST), float3(0)), full);
    o.mask = float4(.35 * (1 - s.foam) * full, 0, 0, .35 * (1 - s.foam) * full);
    return o;
}

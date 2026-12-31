#pragma once
#include "common.slang"
#ifdef RASTER
#include "rooms.slang"

static const uint ROOF_RANGE = 400;
static const uint ROOF_SIZE = 1024;
#endif

float2 roof_plane(AirView a, float3 p) { return p.xz - a.rain_dir.xz / a.rain_dir.y * p.y; }
float3 roof_place(AirView a, float2 q, float y) {
    float2 s = a.rain_dir.xz / a.rain_dir.y * y;
    return float3(q.x + s.x, y, q.y + s.y);
}
float roof_share(float2 away, float size, float from) {
    return smoothstep(size * .47, size * from, max(abs(away.x), abs(away.y)));
}
float roof_near(AirView a, float2 away) { return roof_share(away, a.roof_size, .41); }
float roof_far(AirView a, float2 away) { return roof_share(away, a.roof_far_size, .30); }
static const float CROWN = .45;
float marked_plant(float y, bool plant) { return asfloat(asuint(y) & ~1u | uint(plant)); }
float roof_covers(float4 h, float2 r, float y, bool near) {
    float slack = near ? .16 : 1.6;
    float4 o = 1 - smoothstep(slack, slack * 2.6, h - y);
#ifndef RASTER
    o = max(o, float4(asuint(h) & 1) * CROWN);
#endif
    return lerp(lerp(o.w, o.z, r.x), lerp(o.x, o.y, r.x), r.y);
}
float roof_mix(float near, float far, float fine, float coarse) { return lerp(lerp(1, coarse, far), fine, near); }
#ifdef RASTER
float2 on_roof_map(float4 at, float2 q) { return (q - at.xy) * at.w + .5; }
float4 roof_heights(float4 at, uint id, float2 q) {
    float4 z = shadow_map(id).GatherRed(S_POINT, on_roof_map(at, q));
    return select(z > 0, at.z + z * float(ROOF_RANGE), float4(-1e4));
}
float roof_top(AirView a, float2 q) { return a.roof == NONE ? -1e4 : roof_heights(a.roof_at, a.roof, q).x; }
#else
float roof_top(AirView a, float2 q) { return map(a.roof).SampleLevel(S_REPEAT, q / a.roof_size, 0).x; }
#endif

float roof_open(AirView a, float2 q, float y, bool near) {
    float size = near ? a.roof_size : a.roof_far_size;
    uint id = near ? a.roof : a.roof_far;
#ifdef RASTER
    float4 at = near ? a.roof_at : a.roof_far_at;
    float2 r = frac(on_roof_map(at, q) * float(ROOF_SIZE) - .5);
    float4 h = roof_heights(at, id, q);
#else
    float2 u = q / size, r = frac(u * tex_size(id) - .5);
    float4 h = image(id).GatherRed(S_REPEAT, u);
#endif
    return roof_covers(h, r, y, near);
}
float open_sky(Scene f, float3 p) {
    AirView a = view(f.air);
#ifdef RASTER
    if (a.roof == NONE) return 1 - indoor_at(f, p);
#endif
    float2 q = roof_plane(a, p), away = q - roof_plane(a, f.cam);
    float near = roof_near(a, away), far = 0, coarse = 1;
    if (near < 1) {
        far = roof_far(a, away);
        if (far <= 0) return 1;
        coarse = roof_open(a, q, p.y, false);
    }
    return roof_mix(near, far, near > 0 ? roof_open(a, q, p.y, true) : 1, coarse);
}
float open_sky_once(Scene f, float3 p) {
#ifdef RASTER
    return open_sky(f, p);
#else
    AirView a = view(f.air);
    float2 q = roof_plane(a, p), away = q - roof_plane(a, f.cam);
    float near = roof_near(a, away), open = 1;
    int last = near > 0 ? 1 : 0;
    [loop] for (int k = near < 1 ? 0 : 1; k <= last; k++) {
        float share = k == 1 ? near : roof_far(a, away);
        if (share <= 0) return 1;
        open = lerp(open, roof_open(a, q, p.y, k == 1), share);
    }
    return open;
#endif
}

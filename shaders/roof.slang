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
float roof_share(Scene f, float2 q, float size) {
    float2 d = abs(q - roof_plane(view(f.air), f.cam));
    return smoothstep(size * .47, size * .41, max(d.x, d.y));
}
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
    float size = near ? a.roof_size : a.roof_far_size, slack = near ? .16 : 1.6;
    uint id = near ? a.roof : a.roof_far;
#ifdef RASTER
    float4 at = near ? a.roof_at : a.roof_far_at;
    float2 r = frac(on_roof_map(at, q) * float(ROOF_SIZE) - .5);
    float4 h = roof_heights(at, id, q);
#else
    float2 u = q / size, r = frac(u * tex_size(id) - .5);
    float4 h = image(id).GatherRed(S_REPEAT, u);
#endif
    float4 o = 1 - smoothstep(slack, slack * 2.6, h - y);
    return lerp(lerp(o.w, o.z, r.x), lerp(o.x, o.y, r.x), r.y);
}
float open_sky(Scene f, float3 p) {
    AirView a = view(f.air);
#ifdef RASTER
    if (a.roof == NONE) return 1 - indoor_at(f, p);
#endif
    float2 q = roof_plane(a, p);
    float near = roof_share(f, q, a.roof_size), o = 1;
    if (near < 1) {
        float far = roof_share(f, q, a.roof_far_size);
        if (far <= 0) return 1;
        o = lerp(1, roof_open(a, q, p.y, false), far);
    }
    return near > 0 ? lerp(o, roof_open(a, q, p.y, true), near) : o;
}

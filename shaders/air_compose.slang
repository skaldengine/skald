#pragma once
#include "air.slang"
#include "cloud_shade.slang"
#include "far_air.slang"
#include "night.slang"
#include "rainbow.slang"
#include "sun_veil.slang"

float4 clouds_here(Frame* f, float2 uv, float3 d, float t, out float far) {
    far = t;
    if (before_clouds(f, d, t)) return float4(0, 0, 0, 1);
    uint w, h;
    T2[f->air->clouds].GetDimensions(w, h);
    float2 p = uv * float2(w, h) - .5, b = floor(p), r = p - b;
    float lim = t >= 1e4 ? 1000 : t * 1e-3;
    float4 s = 0;
    float ws = 0;
    far = 0;
    for (int i = 0; i < 4; i++) {
        int2 o = int2(i & 1, i >> 1), q = clamp(int2(b) + o, int2(0), int2(w, h) - 1);
        float2 n = T2[f->air->cloud_info].Load(int3(q, 0)).xy;
        float g = (o.x == 0 ? 1 - r.x : r.x) * (o.y == 0 ? 1 - r.y : r.y);
        g *= exp(-abs(log2(max(n.y, .001) / max(lim, .001))) * 4) + 1e-4;
        s += T2[f->air->clouds].Load(int3(q, 0)) * g;
        far += n.x * g;
        ws += g;
    }
    far *= 1000 / ws;
    s /= ws;
    if (t < 1e4) s = lerp(s, float4(0, 0, 0, 1), saturate((far - t) / max(t * .12, 30)));
    return s;
}

float2 through_air(Frame* f, float2 uv, float3 d, float t, inout float3 c) {
    Air* a = f->air;
    float2 cloud = 0;
    if (a->on == 0) return 0;
    bool sky = t >= 1e4;
    if ((a->on & AIR_SKY) != 0 && !sky) {
        float4 l = far_air(f, uv, t);
        c = c * l.a + l.rgb;
    }
    float4 s = float4(0, 0, 0, 1);
    if ((a->on & AIR_CLOUDS) != 0) {
        float far;
        s = clouds_here(f, uv, d, t, far);
        if (s.a < .999) {
            cloud = float2(far, 1 - s.a);
            if ((a->on & AIR_SKY) != 0) {
                float4 l = far_air(f, uv, far);
                s.rgb = s.rgb * l.a + l.rgb * (1 - s.a);
            } else
                s.rgb = lerp(s.rgb, f->sky_horizon * f->sky_intensity * (1 - s.a), 1 - exp(-far / 38000));
            if (!sky) c = c * s.a + max(s.rgb, 0);
        } else
            s = float4(0, 0, 0, 1);
    }
    if (sky && (a->on & (AIR_CLOUDS | AIR_SKY)) != 0) c = through_clouds(f, d, c, s.a) + max(s.rgb, 0);
    c = max(c + rainbow(f, d, sky ? 6000 : t), 0);
    return cloud;
}

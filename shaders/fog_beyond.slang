#pragma once
#include "ambient.slang"
#include "cloud_shade.slang"
#include "haze.slang"
#include "math.slang"
#include "noise.slang"

float4 fog_within(Scene f, uint tex, float2 uv, uint2 px, float z) {
    uint w, h, n;
    volume(tex).GetDimensions(w, h, n);
    float2 j = blue2(f, px, 6) - .5;
    float s = pow(saturate(z / f.fog_far), 1 / 2.2) - .5 / n;
    return volume(tex).SampleLevel(S_LINEAR, float3(uv + j / float2(w, h) * .8, s), 0);
}
float4 fog_from(Scene f, float3 o, float3 d, float t0, float t1) {
    if (air(f).on == 0 || t1 <= t0) return float4(0, 0, 0, 1);
    float y = o.y, H = f.fog_height, s = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float upper = s > 0 ? min(t1, max(900 - y, 0) / s) : t1;
    float a = max(y + s * t0, 0), b = max(y + s * t1, 0);
    float lower = min(abs((exp(-a / H) - exp(-b / H)) * H / s), t1 - t0) * 1.2;
    float od = f.fog_density * (lower + .10 * max(upper - t0, 0));
    if (od < .002) return float4(0, 0, 0, 1);
    float3 l = f.sun_color * cloud_shade(f, o + d * min(t1, 400)) * sun_in_fog(f, dot(d, f.sun_dir))
        + ambient_fog(f, o + d * t0);
    l *= lerp(float3(1), air(f).sand_color, saturate(air(f).sand * 1.5));
    return float4(l * (1 - exp(-od)), exp(-od));
}
float4 fog_between(Scene f, float3 d, float t0, float t1) { return fog_from(f, f.cam, d, t0, t1); }
void fog_beyond(Scene f, float3 d, float t0, float t1, inout float3 c) {
    float4 v = fog_between(f, d, t0, t1);
    c = c * v.a + v.rgb;
}

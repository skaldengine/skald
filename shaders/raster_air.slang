#pragma once
#include "air.slang"
#include "cloud_shade.slang"
#include "far_air.slang"
#include "fog_beyond.slang"
#include "haze.slang"
#include "night.slang"
#include "rainbow.slang"
#include "raster_dome.slang"
#include "sky.slang"
#include "sun_veil.slang"

float3 backdrop(Scene f, float3 d) {
    if ((air(f).on & AIR_SKY) == 0) return sky_in_view(f, d);
    return (sky_air(f, d) + sky_behind(f, d)) * f.sky_intensity * f.sky_look;
}
void bank_beyond(Scene f, float3 d, float t0, float t1, inout float3 c) {
    AirView a = air(f);
    if (a.bank <= 0) return;
    float rise = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float x = (a.bank_y - a.bank_h * 4 - f.cam.y) / rise, y = (a.bank_y + a.bank_h * .8 - f.cam.y) / rise;
    float from = max(t0, min(x, y)), way = min(min(t1, 9000), max(x, y)) - from;
    if (way <= 0) return;
    float through = exp(-way * a.bank * .7);
    float3 l = f.sun_color * (cloud_shade(f, f.cam + d * from) * (hg(dot(d, f.sun_dir), .7) * .35 + .03));
    c = c * through + (l + f.ambient * (.9 / PI)) * (1 - through);
}
float4 fog_grid(Scene f, float2 uv, float z) {
    uint w, h, n;
    volume(f.fog_tex).GetDimensions(w, h, n);
    float s = pow(saturate(z / f.fog_far), 1 / 2.2) - .5 / n;
    return volume(f.fog_tex).SampleLevel(S_LINEAR, float3(uv, s), 0);
}

float3 through_air(Scene f, float2 uv, float3 c, float3 d, float t, bool sky) {
    AirView a = air(f);
    bool computed = (a.on & AIR_SKY) != 0;
    if (computed && !sky) {
        float4 l = far_air(f, uv, t);
        c = c * l.a + l.rgb;
    }
    if (sky && (a.on & (AIR_CLOUDS | AIR_SKY)) != 0) {
        float4 s = (a.on & AIR_CLOUDS) != 0 ? dome_at(f, d) : float4(0, 0, 0, 1);
        c = through_clouds(f, d, c, s.a) + s.rgb;
    }
    if (a.on != 0) {
        float reach = sky ? 9000 : t;
        c = max(c + rainbow(f, d, min(reach, 6000)), 0);
        bank_beyond(f, d, f.fog_far, reach, c);
        fog_beyond(f, d, f.fog_far, reach, c);
    }
    float4 fog = fog_grid(f, uv, sky ? f.fog_far : t * dot(d, -float3(f.view[2].xyz)));
    float3 level = normalize(float3(d.x, max(d.y, .02), d.z)), behind = 0;
    float fade = !sky && f.fog_fade > 0 ? smoothstep(.15, 1, t / f.fog_fade) : 0;
    if (fade > 0) behind = sky_map(f, level, 2) * f.sky_look;
    fog.rgb = lerp(fog.rgb, behind * (1 - fog.a), fade);
    c = lerp(c, c * fog.a + fog.rgb, sky ? f.fog_sky : 1);
    float k = sky || computed ? 0 : 1 - exp(-haze_depth(f, d, t));
    if (k <= 0) return c;
    float3 haze = lerp(sky_base(f, level) * .8 * f.sky_look, f.fog_color, f.fog_own);
    return lerp(c, lerp(haze, behind, fade), k);
}

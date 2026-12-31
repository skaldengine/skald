#pragma once
#include "night.slang"
#include "sky.slang"
#include "sun_glow.slang"

float fog_way(Scene f, float rise, float t) {
    float y = max(f.cam.y, 0), H = max(f.fog_height, .01);
    float low = min((exp(-y / H) - exp(-(y + rise * t) / H)) * H / rise, t);
    return low * 1.2 + .10 * min(t, max(900 - y, 0) / rise);
}
float fog_before_sun(Scene f, float3 d) {
    float rise = max(d.y, 1e-3), near = fog_way(f, rise, f.fog_far), all = fog_way(f, rise, 9000);
    return lerp(1, exp(-f.fog_density * near), f.fog_sky) * exp(-f.fog_density * max(all - near, 0));
}
float3 through_clouds(Scene f, float3 d, float3 c, float through) {
    AirView a = air(f);
    bool computed = (a.on & AIR_SKY) != 0;
    if (computed ? !sun_shows(f) || d.y < -.05 : f.moon != 0) return c * through;
    float far = computed ? sun_far(f, d) : painted_far(f, d);
    if (far >= SUN_GLOW) return c * through;
    float3 disc = computed ? sun_disc(f, d) * f.sky_intensity * f.sky_look
                           : painted_disc(f, d) + photo_disc(f, d) * f.sky_look;
    float3 bright = computed ? sun_bright(f, sun_arriving(f, d)) * f.sky_intensity * f.sky_look : painted_bright(f);
    float fog = computed ? max(fog_before_sun(f, d), 1e-3) : 1, veil = computed ? haze_veil(f) : 1;
    return max(c - disc, 0) * through + sun_spread(disc, bright, far, through * fog * veil) / fog;
}

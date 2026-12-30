#pragma once
#include "night.slang"
#include "sky.slang"
#include "sun_glow.slang"

float3 through_clouds(Scene f, float3 d, float3 c, float through) {
    AirView a = air(f);
    bool computed = (a.on & AIR_SKY) != 0;
    if (computed ? !sun_shows(f) || d.y < -.05 : f.moon != 0) return c * through;
    float far = computed ? length(d - a.sun_dir) / max(f.sun_radius, 1e-4) : painted_far(f, d);
    if (far >= SUN_GLOW) return c * through;
    float3 disc = computed ? sun_disc(f, d) * f.sky_intensity * f.sky_look
                           : painted_disc(f, d) + photo_disc(f, d) * f.sky_look;
    float3 bright = computed ? sun_bright(f, d) * f.sky_intensity * f.sky_look : painted_bright(f);
    return max(c - disc, 0) * through + sun_spread(disc, bright, far, through);
}

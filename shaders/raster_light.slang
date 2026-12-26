#pragma once
#include "ambient.slang"
#include "composite_fabric.slang"
#include "composite_paint.slang"
#include "haze.slang"
#include "material_pixel.slang"
#include "raster_lamps.slang"
#include "sky.slang"
#include "sun_shadow.slang"
#include "surface_light.slang"

float sun_open(Scene f, float3 p) { return 1 - indoor_at(f, p); }

float3 mirrored(Scene f, float3 p, float3 d, float rough) {
    float mip = clamp(log2(max(sq(rough), 1e-3) * 90), 0, 6);
    return sky_map(f, d, mip) * (1 - indoor_at(f, p));
}

float3 lit(Scene f, GOut o, float3 p, int2 px) {
    Pixel s;
    s.p = p;
    s.n = oct_dec(o.normal.xy * 2 - 1);
    s.v = normalize(f.cam - p);
    s.albedo = o.albedo.rgb;
    s.ao = o.albedo.a;
    s.rough = o.material.x;
    s.metal = o.material.y;
    s.sss = o.material.z;
    s.special = o.material.w;
    s.diff = ambient_at(f, p, s.n);
    float3 e = o.emissive.rgb, g = oct_dec(o.normal.zw * 2 - 1);
    bool shown = dot(s.n, f.sun_dir) > 0 || s.special > .01 || s.sss > 0;
    s.sun = shown ? sun_shadow(f, p, g, float2(px)) : 0;
    bool skin = is_kind(s.special, K_SKIN), only_lamps = skin || is_kind(s.special, K_HAIR);
    if (only_lamps) {
        s.spec = lamps_on_face(f, p, skin ? g : s.n, skin ? WRAP_SKIN : WRAP_HAIR, skin ? g : s.n);
    } else {
        LampSurf face = face_of(p, s.n, s.v, s.albedo, o.material);
        face.channels = CHANNELS;
        if (face.eye) face.nd = g;
        LampSum near = lamps_on(f, face, g);
        s.diff += near.diff;
        s.spec = mirrored(f, p, reflect(-s.v, s.n), s.rough) + near.spec;
    }
    if (is_kind(s.special, K_FUR)) return fur(f, s, normalize(e * 2 - 1));
    if (RICH && is_kind(s.special, K_PAINT)) return paint(f, s, e);
    if (RICH && is_fabric(s.special)) return fabric(f, s, e);
    if (s.special <= .01 || s.special >= .08) return surface(f, s) + e;
    if (skin && dot(g, f.sun_dir) <= 0) s.sun = 0;
    return flesh(f, s, g, px) + e;
}

float3 through_air(Scene f, float3 c, float3 d, float t, bool sky) {
    if (f.fog_density <= 0) return c;
    float far = min(t, sky ? f.fog_far : 900), rise = abs(d.y) < 1e-3 ? 1e-3 : d.y;
    float low = max(f.cam.y, 0), top = max(f.cam.y + rise * far, 0);
    float dense = min(abs((exp(-low / f.fog_height) - exp(-top / f.fog_height)) * f.fog_height / rise), far);
    float k = 1 - exp(-f.fog_density * (dense * 1.2 + far * .1));
    float3 fog = f.sun_color * sun_open(f, f.cam) * sun_in_fog(f, dot(d, f.sun_dir));
    fog += ambient_fog(f, f.cam + d * min(far, f.fog_far));
    if (!sky && f.fog_fade > 0) {
        float3 behind = sky_map(f, normalize(float3(d.x, max(d.y, .01), d.z)), 2) * f.sky_look;
        fog = lerp(fog, behind, smoothstep(.15, 1, t / f.fog_fade));
    }
    return lerp(c, fog, k * (sky ? f.fog_sky : 1));
}

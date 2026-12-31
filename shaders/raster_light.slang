#pragma once
#include "ambient.slang"
#include "cloud_shade.slang"
#include "composite_fabric.slang"
#include "composite_paint.slang"
#include "material_pixel.slang"
#include "raster_lamps.slang"
#include "sky.slang"
#include "sun_shadow.slang"
#include "surface_light.slang"

float3 mirrored(Scene f, float3 p, float3 d, float rough) {
    float mip = clamp(log2(max(sq(rough), 1e-3) * 90), 0, 6);
    return sky_map(f, d, mip) * (1 - indoor_at(f, p));
}

float3 bounced(float open, float3 c) {
    float3 a = 2.0404 * c - .3324, b = 4.7951 * c - .6417, d = 2.7552 * c + .6903;
    return max(float3(open), ((open * a - b) * open + d) * open);
}

static const float3 GROUND = float3(.15, .17, .09);
static bool PLANT = false;

float3 from_ground(Scene f, float3 p, float3 n) {
    float sun = max(f.sun_dir.y, 0) * (1 - indoor_at(f, p)) / PI;
    return GROUND * f.sun_color * (sun * (.5 - .5 * n.y));
}

float3 lit(Scene f, GOut o, float3 p, int2 px, float2 close, float4 mirror) {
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
    float3 around = ambient_at(f, p, s.n);
    if (PLANT) around += from_ground(f, p, s.n);
    s.diff = around * bounced(close.x, s.albedo * (1 - s.metal));
    LAMP_TURN = turn_at(f, float2(px));
    float3 e = o.emissive.rgb, g = oct_dec(o.normal.zw * 2 - 1);
    s.seen = far_side_of(s.special, s.n, g);
    bool shown = dot(s.n, f.sun_dir) > 0 || s.special > .01 || s.sss > 0;
    s.sun = shown ? sun_shadow(f, p, g, float2(px)) * cloud_shade(f, p) * close.y : 0;
    bool skin = is_kind(s.special, K_SKIN), only_lamps = skin || is_kind(s.special, K_HAIR);
    if (only_lamps) {
        s.spec = lamps_on_face(f, p, skin ? g : s.n, skin ? WRAP_SKIN : WRAP_HAIR, skin ? g : s.n);
    } else {
        LampSurf face = face_of(p, s.n, s.v, s.albedo, o.material);
        face.channels = CHANNELS;
        if (face.eye) face.nd = g;
        face.seen = s.seen;
        LampSum near = lamps_on(f, face, g);
        float nv = saturate(dot(s.n, s.v)), shine = saturate(pow(nv + close.x, exp2(-16 * s.rough - 1)) - 1 + close.x);
        s.diff += near.diff;
        s.spec = lerp(mirrored(f, p, reflect(-s.v, s.n), s.rough) * shine, mirror.rgb, mirror.a) + near.spec;
    }
    if (is_kind(s.special, K_FUR)) return fur(f, s, normalize(e * 2 - 1));
    if (RICH && is_paint(s.special)) return paint(f, s, e);
    if (RICH && is_fabric(s.special)) return fabric(f, s, e);
    if (s.special <= .01 || s.special >= .08) return surface(f, s) + e;
    if (skin && dot(g, f.sun_dir) <= 0) s.sun = 0;
    return flesh(f, s, g, px) + e;
}

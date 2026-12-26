#define RASTER
#include "ambient.slang"
#include "cloud_density.slang"
#include "cloud_shade.slang"
#include "haze.slang"
#include "mist_shape.slang"
#include "noise.slang"
#include "sun_shadow.slang"
#include "view.slang"

struct Push {
    Ref<Frame> f;
    uint3 size;
    uint made;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] [format("rgba16f")] WTexture3D<float4> MADE;
void make(uint3 at, float4 c) { MADE.Store(at, c); }
#else
void make(uint3 at, float4 c) { RW3[pc.made][at] = c; }
#endif

float slice_end(Scene f, float s) { return f.fog_far * pow(s, 2.2); }

float low_share(Scene f, float a, float b) {
    float H = f.fog_height;
    a = max(a, 0);
    b = max(b, 0);
    float x = exp(-a / H), y = exp(-b / H), way = abs(b - a);
    return way < .02 * H ? (x + y) * .5 : abs(x - y) * H / way;
}
float4 density(Scene f, float3 p, float low, float foot) {
    float3 o = p - f.origin;
    float2 drift = air(f).drift * .0625;
    float n = fbm_seen(o * float3(.22, .5, .22) - float3(drift.x, 0, drift.y), 3, foot * .3);
    float4 den = f.fog_density * (low * lerp(.35, 2.1, n) + .10);
    for (uint k = 0; k < f.mists_n; k++) {
        Mist m = f.mists[k];
        den += float4(m.color, 1) * mist_at(f, m, p, o);
    }
    if (air(f).bank > 0) den += bank_at(f, p);
    return max(den, 2e-5);
}

[shader("compute")] [numthreads(8, 8, 1)]
void fog_columns(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size.xy)) return;
    Scene f = scene(pc.f);
    AirView a = air(f);
    float2 uv = (float2(id.xy) + .5) / float2(pc.size.xy);
    float3 d = ray_dir(f, uv);
    float along = 1 / max(dot(d, -float3(f.view[2].xyz)), .1);
    float wide = length(ray_dir(f, uv + float2(1. / pc.size.x, 0)) - d), phase = sun_in_fog(f, dot(d, f.sun_dir));
    float3 sand = lerp(float3(1), a.sand_color, saturate(a.sand * 1.5)), c = 0;
    float t = 1, last = 0;
    for (uint z = 0; z < pc.size.z; z++) {
        float end = slice_end(f, float(z + 1) / pc.size.z), mid = slice_end(f, (float(z) + .5) / pc.size.z);
        float dz = end - last, rise = d.y * along;
        float3 p = f.cam + d * (mid * along);
        float low = low_share(f, f.cam.y + rise * last, f.cam.y + rise * end);
        float cell = max(wide * mid, dz * .5), sun = cloud_shade(f, p) * sun_in_air(f, p, cell);
        float4 den = density(f, p, low, cell);
        float3 l = f.sun_color * (phase * sun) + ambient_fog(f, p);
        float gone = exp(-den.a * dz);
        c += l * sand * den.rgb * (t * (1 - gone) / den.a);
        t *= gone;
        last = end;
        make(uint3(id.xy, z), float4(min(c, F16_MOST), t));
    }
}

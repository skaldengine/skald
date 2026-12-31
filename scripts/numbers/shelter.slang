#include "common.slang"
#include "noise.slang"
#include "roof.slang"

static const uint SAMPLES = 3000;
static const float SIZE_NEAR = 64, SIZE_FAR = 512;
struct On {
    Air* air;
    float* unused;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float crown(float2 q) {
    float2 p = q * .8, i = floor(p);
    float4 c = float4(hash31(float3(i, 5)), hash31(float3(i + float2(1, 0), 5)), hash31(float3(i + float2(0, 1), 5)),
        hash31(float3(i + 1, 5)));
    return cell_slope(c, p - i).x > .55 ? marked_plant(8, true) : -1e4;
}
float open_under(AirView a, float2 q, float y, bool near) {
    float cell = near ? .125 : 2;
    float2 u = q / cell - .5, i = (floor(u) + .5) * cell, e = float2(cell, 0);
    float4 h = float4(crown(i + e.yx), crown(i + cell), crown(i + e), crown(i));
    return roof_covers(h, frac(u), y, near);
}

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    Air* air = on.air;
    air->rain_dir = normalize(float3(.2, -1, .1));
    air->roof_size = SIZE_NEAR;
    air->roof_far_size = SIZE_FAR;
    AirView a = view(air);
    float at = id.y * .01, d = id.x == 0 ? lerp(16., 36., at) : lerp(120., 260., at), open = 0, wet = 0;
    uint s = seed_of(id.xy, 7, 1);
    for (uint k = 0; k < SAMPLES; k++) {
        float2 cam = float2(rnd(s), rnd(s)) * 900;
        float3 p = float3(cam.x + rnd(s) * 7 - 3.5, 0, cam.y + d);
        float2 q = roof_plane(a, p), away = q - roof_plane(a, float3(cam.x, 1.3, cam.y));
        float fine = open_under(a, q, p.y, true), coarse = open_under(a, q, p.y, false);
        float o = roof_mix(roof_near(a, away), roof_far(a, away), fine, coarse);
        open += o / SAMPLES;
        wet += saturate(o * 1.4 - (1 - o * .9) * .4) / SAMPLES;
    }
    on.o[(id.x * 101 + id.y) * 2] = open;
    on.o[(id.x * 101 + id.y) * 2 + 1] = wet;
}

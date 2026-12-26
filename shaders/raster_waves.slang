#define RASTER
#include "common.slang"
#include "math.slang"
#include "noise.slang"

struct Push {
    Ref<Frame> f;
    uint2 size;
    uint made;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] [format("rgba16f")] WTexture2D<float4> MADE;
void make(uint2 px, float4 c) { MADE.Store(px, c); }
#else
void make(uint2 px, float4 c) { RW[pc.made][px] = c; }
#endif

static const uint TRAINS = 44, NOISES = 20;

[shader("compute")] [numthreads(8, 8, 1)]
void wave_tile(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    float2 p = (float2(id.xy) + .5) / float2(pc.size) * 2 * PI, slope = 0;
    float bend = 0, all = 0, most = 0, net = 0;
    uint s = 7;
    for (uint k = 0; k < TRAINS; k++) {
        float long = 2 * pow(18, (k + rnd(s)) / TRAINS), turn = (rnd(s) + rnd(s) + rnd(s) - 1.5) * 1.5;
        float2 way = round(float2(cos(turn), sin(turn)) * long);
        float shift = rnd(s) * 2 * PI, n = max(length(way), 1), high = pow(n, -.35);
        float a = dot(way, p) + shift, crest = exp(sin(a) - 1) * 1.6;
        slope += way / n * (high * crest * cos(a));
        bend += high * n * crest * (sq(cos(a)) - sin(a));
        all += sq(high) * .5;
        most += sq(high * n) * .5;
    }
    for (uint k = 0; k < NOISES; k++) {
        float long = 3 * pow(9, (k + rnd(s)) / NOISES), turn = rnd(s) * 2 * PI;
        net += sin(dot(round(float2(cos(turn), sin(turn)) * long), p) + rnd(s) * 2 * PI);
    }
    float foam = 1 - saturate(abs(net) / sqrt(NOISES * .5) * .75);
    make(id.xy, float4(slope / sqrt(all), foam, bend / sqrt(most)));
}

#include "flat_types.slang"

struct Look {
    float3 shadows;
    float exposure;
    float3 lights;
    float contrast, saturation, bloom, bloom_from, vignette, grain, fringe, heat, mosaic, scan, bend;
    float4 flash;
    float2 iris_at;
    float iris;
    uint shock_count;
    float4 shocks[4];
};
struct Push {
    Ref<Flat> f;
    Ref<Look> look;
    uint src, dst, aux, mode;
    float2 size, src_size;
    float scale;
    float2 rest;
    float fade, backdrop, amount;
};
PASS(Push);

#ifdef WEB
[[vk::binding(4, 2)]] Texture2D<float4> SRC;
[[vk::binding(5, 2)]] Texture2D<float4> AUX;
[[vk::binding(6, 2)]] [format("rgba16f")] WTexture2D<float4> DST;
[[vk::binding(7, 2)]] [format("rgba8")] WTexture2D<float4> PICTURE;
#else
#define SRC T2[pc.src]
#define AUX T2[pc.aux]
#define DST RW[pc.dst]
#define PICTURE RW[pc.dst]
#endif
#define LOOK ONE(pc.look)

float3 take(float2 uv) { return SRC.SampleLevel(S_LINEAR, uv, 0).rgb; }

[shader("compute")] [numthreads(8, 8, 1)]
void down(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size, t = 1 / pc.src_size;
    float3 c = take(uv) * .125;
    static const float2 IN[4] = { float2(-1, -1), float2(1, -1), float2(-1, 1), float2(1, 1) };
    for (int i = 0; i < 4; i++) {
        c += take(uv + IN[i] * t) * .125;
        c += take(uv + IN[i] * t * 2) * .03125;
        c += take(uv + (i < 2 ? float2(i * 2 - 1, 0) : float2(0, i * 2 - 5)) * t * 2) * .0625;
    }
    if (pc.mode == 1) {
        c = min(c * LOOK.exposure, 40);
        float m = max(max(c.r, c.g), c.b), k = LOOK.bloom_from;
        float soft = saturate((m - k + .3) / .6);
        c *= max(m - k, soft * soft * .3) / max(m, 1e-4);
    }
    DST.Store(id.xy, float4(c, 1));
}
[shader("compute")] [numthreads(8, 8, 1)]
void up(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size, t = 1 / pc.src_size;
    float3 c = 0;
    for (int y = -1; y <= 1; y++)
        for (int x = -1; x <= 1; x++) c += take(uv + float2(x, y) * t) * (2 - abs(x)) * (2 - abs(y)) / 16;
    DST.Store(id.xy, float4(AUX.SampleLevel(S_LINEAR, uv, 0).rgb + c * pc.amount, 1));
}

float3 coded(float3 c) { return select(c <= .0031308, c * 12.92, 1.055 * pow(max(c, 1e-6), 1 / 2.4) - .055); }

float2 crisp(float2 p) {
    float2 i = floor(p), f = p - i;
    return i + clamp(f * pc.scale, 0, .5) + clamp((f - 1) * pc.scale + .5, 0, .5);
}
float3 picture(float2 px) {
    float2 p = pc.src_size * .5 + (px - pc.size * .5) / pc.scale + pc.rest;
    if (FLAT.pixel) p = crisp(p);
    float2 uv = p / pc.src_size;
    float3 c = take(uv);
    if (pc.backdrop > 0) {
        float3 b = 0;
        for (int i = 0; i < 24; i++) {
            float a = i * 2.399963, r = sqrt((i + .5) / 24) * pc.size.y * .022 / pc.scale;
            b += take(uv + float2(cos(a), sin(a)) * r / pc.src_size);
        }
        c = lerp(c, b / 24 * .55, pc.backdrop);
    }
    return c;
}
float2 bent(float2 px, out bool outside) {
    View<Look> l = LOOK;
    outside = false;
    float metre = FLAT.texels * pc.scale;
    if (l.bend > 0) {
        float2 q = px / pc.size * 2 - 1;
        q *= 1 + dot(q.yx, q.yx) * .09 * l.bend;
        outside = any(abs(q) > 1);
        px = (q * .5 + .5) * pc.size;
    }
    if (l.mosaic > 1) {
        float k = l.mosaic * pc.size.y / 1080;
        px = (floor(px / k) + .5) * k;
    }
    for (uint i = 0; i < min(l.shock_count, 4); i++) {
        float4 s = l.shocks[i];
        float2 d = px - (pc.size * .5 + s.xy * float2(1, -1) * metre);
        float far = length(d), x = (far / metre - s.z) / .55;
        if (abs(x) < 3) px -= d / max(far, 1e-3) * exp(-x * x) * s.w * .5 * metre;
    }
    if (l.heat > 0) {
        float2 p = px / metre;
        float t = FLAT.time;
        float x = value2(p * float2(1.5, 3) + float2(0, t * 2.6)), y = value2(p * float2(2, 3.5) + float2(9, t * 3.1));
        px += (float2(x, y) - .5) * l.heat * .12 * metre;
    }
    return px;
}
float3 shoulder(float3 c) {
    float m = max(max(c.r, c.g), max(c.b, 1e-4));
    if (m <= .75) return c;
    float to = .75 + .25 * (1 - exp(-(m - .75) * 2.4));
    return lerp(c * to / m, to, saturate((m - 1.2) * .11));
}

[shader("compute")] [numthreads(8, 8, 1)]
void finish(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    View<Look> l = LOOK;
    float2 at0 = id.xy + .5, q = at0 / pc.size - .5;
    bool outside;
    float2 px = bent(at0, outside);
    float3 c = picture(px);
    if (l.fringe > 0) {
        float2 d = q * dot(q, q) * l.fringe * pc.size.y * .02;
        c.r = picture(px + d).r;
        c.b = picture(px - d).b;
    }
    c *= l.exposure;
    float2 at = (pc.src_size * .5 + (px - pc.size * .5) / pc.scale + pc.rest) / pc.src_size;
    if (FLAT.lit && FLAT.air > 0) {
        float3 a = FRONT_OF(FLAT).SampleLevel(S_LINEAR, at, 0).rgb;
        float w = FRONT_OF(FLAT).SampleLevel(S_LINEAR, at, 0).a;
        c += a / max(lum(a), 1e-4) * w * FLAT.air * l.exposure;
    }
    c += AUX.SampleLevel(S_LINEAR, at, 0).rgb * l.bloom * .35;
    float v = lum(c), k = smoothstep(0, .6, v);
    c *= lerp(l.shadows, l.lights, k);
    c = max(lerp(lum(c), c, l.saturation), 0);
    if (l.contrast != 1) c = .18 * pow(c / .18, l.contrast);
    c *= 1 - l.vignette * smoothstep(.1, .75, dot(q, q) * 1.6);
    c = lerp(c, l.flash.rgb, saturate(l.flash.a));
    c = coded(shoulder(c)) * pc.fade;
    if (l.scan > 0) {
        float row = FLAT.pixel ? pc.scale : pc.size.y / 270;
        c *= 1 - l.scan * .55 * smoothstep(.25, .5, abs(frac(px.y / row) - .5));
    }
    if (l.iris > 0) {
        float metre = FLAT.texels * pc.scale;
        float2 m = pc.size * .5 + l.iris_at * float2(1, -1) * metre;
        float2 far = max(m, pc.size - m);
        float r = length(far) * (1 - l.iris) - 1;
        c *= saturate(r - length(px - m) + .5);
    }
    if (outside) c = 0;
    float n = hash12(at0 + frac(FLAT.time) * 61) - .5;
    c += n * (l.grain * .06 + 1 / 255.0);
    PICTURE.Store(id.xy, float4(saturate(c), 1));
}

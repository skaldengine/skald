#include "flat_types.slang"

struct Push {
    Ref<Flat> f;
    uint emit, far, dst, level;
    uint3 out_rw;
    uint last;
    float2 size;
    float per;
    uint near;
    uint src_rw, dst_rw;
    float2 dst_size;
};
PASS(Push);

#ifdef WEB
[[vk::binding(4, 2)]] Texture2D<float4> EMIT;
[[vk::binding(5, 2)]] Texture2D<float4> FAR;
[[vk::binding(6, 2)]] [format("rgba16f")] WTexture2D<float4> DST;
[[vk::binding(7, 2)]] [format("rgba16f")] WTexture2D<float4> OUT_FRONT;
[[vk::binding(8, 2)]] [format("rgba16f")] WTexture2D<float4> OUT_SIDE;
[[vk::binding(9, 2)]] [format("rgba16f")] WTexture2D<float4> OUT_UP;
[[vk::binding(7, 2)]] Texture2D<float4> GLOW_FRONT;
[[vk::binding(8, 2)]] Texture2D<float4> GLOW_SIDE;
[[vk::binding(9, 2)]] Texture2D<float4> GLOW_UP;
#define FINER(p) EMIT.Load(int3(p, 0))
#else
#define EMIT T2[pc.emit]
#define FAR T2[pc.far]
#define DST RW[pc.dst_rw]
#define OUT_FRONT RW[pc.out_rw.x]
#define OUT_SIDE RW[pc.out_rw.y]
#define OUT_UP RW[pc.out_rw.z]
#define GLOW_FRONT T2[pc.out_rw.x]
#define GLOW_SIDE T2[pc.out_rw.y]
#define GLOW_UP T2[pc.out_rw.z]
#define FINER(p) rw_load(pc.src_rw, p)
#endif

static const float BASE = 1.5;

[shader("compute")] [numthreads(8, 8, 1)]
void pack(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 uv = (id.xy + .5) / pc.size;
    float hard = HARD_OF(FLAT).SampleLevel(S_LINEAR, uv + FLAT.slide, 0).x;
    float3 c = FAR.SampleLevel(S_LINEAR, uv, 0).rgb;
    DST.Store(id.xy, float4(min(c, 30), hard > .5 ? 1 : 0));
}
[shader("compute")] [numthreads(8, 8, 1)]
void shrink(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.dst_size)) return;
    float4 c = 0;
    for (uint i = 0; i < 4; i++) c += FINER(min(id.xy * 2 + uint2(i & 1, i >> 1), uint2(pc.size) - 1));
    DST.Store(id.xy, c / 4);
}

float2 way(uint d, uint n) {
    float a = (d + .5) / n * 2 * PI;
    return float2(cos(a), sin(a));
}
float4 march(float2 from, float2 dir, float len, uint mip) {
    float step = exp2(mip), t = 0;
    float4 o = float4(0, 0, 0, 1);
    for (int i = 0; i < 64 && t < len; i++, t += step) {
        float2 p = from + dir * (t + step * .5);
        if (any(p < 0) || any(p >= pc.size)) break;
        float4 e = EMIT.SampleLevel(S_LINEAR, p / pc.size, mip);
        float through = e.a >= .99 ? 0 : pow(1 - e.a, step);
        float3 light = e.rgb * lerp(step / pc.per * 2.5, 1, e.a);
        o.rgb += o.a * light;
        o.a *= through;
        if (o.a < .01) break;
    }
    return o;
}
[shader("compute")] [numthreads(8, 8, 1)]
void cascade(uint3 id: SV_DispatchThreadID) {
    uint n = pc.level, side = 2u << n, dirs = side * side;
    uint2 grid = uint2(ceil(pc.size / (1u << n)));
    uint2 tile = id.xy / grid, probe = id.xy % grid;
    if (any(tile >= side)) return;
    uint d = tile.y * side + tile.x;
    float2 at = (probe + .5) * (1u << n), dir = way(d, dirs);
    float a = BASE * (exp2(2.0 * n) - 1) / 3, b = BASE * (exp2(2.0 * n + 2) - 1) / 3;
    float4 o = march(at + dir * a, dir, b - a, n);
    float open = o.a;
    if (n < pc.last && o.a > .01) {
        uint side2 = side * 2;
        float2 grid2 = ceil(pc.size / (2u << n)), whole = grid2 * side2;
        float2 q = clamp(at / (2u << n), .5, grid2 - .5);
        float4 far = 0;
        for (uint i = 0; i < 4; i++) {
            uint e = d * 4 + i;
            float2 at = (float2(e % side2, e / side2) * grid2 + q) / float2(pc.dst_size);
            far += FAR.SampleLevel(S_LINEAR, at, 0);
        }
        o.rgb += o.a * far.rgb / 4;
        if (n < pc.near) open *= far.a / 4;
    }
    DST.Store(id.xy, float4(o.rgb, open));
}

struct Sum {
    float4 l0, lx, ly;
};
Sum gather(float2 p) {
    float2 grid = ceil(pc.size);
    Sum s;
    s.l0 = s.lx = s.ly = 0;
    for (uint d = 0; d < 4; d++) {
        float2 dir = way(d, 4), q = clamp(p, .5, grid - .5);
        float4 c = FAR.SampleLevel(S_LINEAR, (float2(d & 1, d >> 1) * grid + q) / pc.dst_size, 0);
        s.l0 += c / 4;
        s.lx += float4(c.rgb * dir.x, 0) / 4;
        s.ly -= float4(c.rgb * dir.y, 0) / 4;
    }
    return s;
}
bool is_hard(float2 p) { return HARD_OF(FLAT).SampleLevel(S_LINEAR, p / pc.size + FLAT.slide, 0).x > .5; }

[shader("compute")] [numthreads(8, 8, 1)]
void collect(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.size)) return;
    float2 p = id.xy + .5;
    Sum s;
    if (!is_hard(p)) {
        s = gather(p);
    } else {
        float n = 0, reach = max(FLAT.soak * pc.per, 1.5);
        s.l0 = s.lx = s.ly = 0;
        for (int i = 0; i < 20; i++) {
            float a = i * 2.399963, r = sqrt((i + .5) / 20);
            float2 q = p + float2(cos(a), sin(a)) * r * reach;
            if (is_hard(q)) continue;
            Sum t = gather(q);
            float w = 1 - r;
            s.l0 += t.l0 * w;
            s.lx += t.lx * w;
            s.ly += t.ly * w;
            n += 1;
        }
        float k = 1 / 3.0;
        s.l0 *= k; s.lx *= k; s.ly *= k;
        s.l0.a = min(s.l0.a, 1);
    }
    OUT_FRONT.Store(id.xy, s.l0);
    OUT_SIDE.Store(id.xy, s.lx);
    OUT_UP.Store(id.xy, s.ly);
}

struct V { float4 pos: SV_Position; [[vk::location(0)]] float2 uv: UV; };
[shader("vertex")]
V add_vs(uint vi: SV_VertexID) {
    float2 q = float2(vi == 1 ? 3 : -1, vi == 2 ? 3 : -1);
    V o;
    o.pos = PLACED(float4(q, 0, 1));
    o.uv = q * .5 + .5;
    return o;
}
struct L {
    [[vk::location(0)]] float4 l0: SV_Target0;
    [[vk::location(1)]] float4 lx: SV_Target1;
    [[vk::location(2)]] float4 ly: SV_Target2;
};
[shader("fragment")]
L add_fs(V v) {
    L o;
    float2 uv = v.uv - FLAT.slide;
    float4 c = GLOW_FRONT.SampleLevel(S_LINEAR, uv, 0);
    o.l0 = float4(c.rgb * PI, 0);
    o.lx = float4(GLOW_SIDE.SampleLevel(S_LINEAR, uv, 0).rgb * PI, c.a);
    o.ly = float4(GLOW_UP.SampleLevel(S_LINEAR, uv, 0).rgb * PI, 0);
    return o;
}

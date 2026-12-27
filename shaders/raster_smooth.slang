#include "bicubic.slang"
#include "math.slang"
#include "taa_color.slang"
#include "view.slang"

struct Push {
    Ref<Frame> f;
    uint fresh;
    uint color;
    uint depth;
    uint motion;
    uint old;
    uint old_depth;
    uint made;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] Texture2D<float4> COLOR;
[[vk::binding(1, 2)]] Texture2D<float> DEPTH;
[[vk::binding(2, 2)]] Texture2D<float4> MOTION;
[[vk::binding(3, 2)]] Texture2D<float4> OLD;
[[vk::binding(4, 2)]] Texture2D<float> OLD_DEPTH;
[[vk::binding(5, 2)]] [format("rgba16f")] WTexture2D<float4> MADE;
float3 color_at(int2 q) { return COLOR.Load(int3(q, 0)).rgb; }
float depth_at(int2 q) { return DEPTH.Load(int3(q, 0)); }
float old_depth_at(int2 q) { return OLD_DEPTH.Load(int3(q, 0)); }
float3 motion_at(int2 q) { return MOTION.Load(int3(q, 0)).xyz; }
float4 old_at(float2 uv, float2 size) { return bicubic(OLD, uv, size); }
void make(uint2 px, float4 c) { MADE.Store(px, c); }
#else
float3 color_at(int2 q) { return T2[pc.color].Load(int3(q, 0)).rgb; }
float depth_at(int2 q) { return T2[pc.depth].Load(int3(q, 0)).x; }
float old_depth_at(int2 q) { return T2[pc.old_depth].Load(int3(q, 0)).x; }
float3 motion_at(int2 q) { return T2[pc.motion].Load(int3(q, 0)).xyz; }
float4 old_at(float2 uv, float2 size) { return bicubic(T2[pc.old], uv, size); }
void make(uint2 px, float4 c) { RW[pc.made][px] = c; }
#endif

static const uint NO_PICTURE = 1, NO_DEPTH = 2;
static const int WIDE = 11;
groupshared float4 POOL[WIDE * WIDE];

struct Around {
    float3 mean, spread, lo, hi, sharp;
    float best;
    int2 front;
    float z;
};

int2 beside(uint i) {
    int s = (i & 1) != 0 ? -1 : 1;
    return i == 0 ? int2(0) : i < 3 ? int2(s, 0) : int2(0, s);
}
int2 middle(Scene f, uint2 px) { return int2(floor((float2(px) + .5) / f.out_res * f.res + f.jitter)); }
float4 pooled(Scene f, int2 q) {
    q = clamp(q, int2(0), int2(f.res) - 1);
    return float4(ycc(tm(color_at(q))), depth_at(q));
}
Around around(Scene f, float2 sp, int2 first, int size) {
    int2 c = int2(floor(sp + f.jitter)), end = int2(f.res) - 1;
    float k = min(f.out_res.x / f.res.x * 1.1, 1.9), ws = 0, wn = 0;
    float3 sum = 0, m1 = 0, m2 = 0;
    Around o;
    o.lo = 1e9;
    o.hi = -1e9;
    o.best = 0;
    o.front = c;
    o.z = -1;
    for (uint i = 0; i < 5; i++) {
        int2 at = c + beside(i), q = clamp(at, int2(0), end);
        at -= first;
        float4 both = size <= WIDE ? POOL[at.y * size + at.x] : pooled(f, q);
        float3 s = both.rgb;
        float2 d = float2(q) + .5 - f.jitter - sp;
        float r2 = dot(d, d), w = lanczos2(r2 * k * k), g = exp(-r2 * 1.4), z = both.a;
        sum += s * w;
        ws += w;
        o.best = max(o.best, w);
        m1 += s * g;
        m2 += s * s * g;
        wn += g;
        o.lo = min(o.lo, s);
        o.hi = max(o.hi, s);
        if (z > o.z) {
            o.z = z;
            o.front = q;
        }
    }
    o.mean = m1 / wn;
    o.spread = sqrt(max(m2 / wn - o.mean * o.mean, float3(0)));
    o.sharp = ws > .05 ? clamp(sum / ws, o.lo, o.hi) : o.mean;
    return o;
}
bool uncovered(Scene f, float2 uv, float2 pu, float z, float drift) {
    int2 a = int2(floor(pu * f.res - .5)), end = int2(f.res) - 1;
    float far = 1;
    for (int i = 0; i < 4; i++) far = min(far, old_depth_at(clamp(a + int2(i & 1, i >> 1), int2(0), end)));
    float3 p = z > 0 ? world_of(f, uv + f.jitter * f.res_inv, z) : f.cam + ray_dir(f, uv) * 1e5;
    return far > 0 && f.near / far < was_deep(f, p, drift) * .96 - .08;
}

[shader("compute")] [numthreads(8, 8, 1)]
void smooth_plain(uint3 id: SV_DispatchThreadID, uint3 tile: SV_GroupID, uint index: SV_GroupIndex) {
    Scene f = scene(pc.f);
    int2 first = middle(f, tile.xy * 8) - 1;
    int size = int(ceil(7 * max(f.res.x / f.out_res.x, f.res.y / f.out_res.y))) + 4;
    if (!saves(f, T_UPSCALE_GROUP)) size = WIDE + 1;
    if (size <= WIDE)
        for (int k = int(index); k < size * size; k += 64) POOL[k] = pooled(f, first + int2(k % size, k / size));
    GroupMemoryBarrierWithGroupSync();
    if (any(float2(id.xy) >= f.out_res)) return;
    float2 uv = (float2(id.xy) + .5) / f.out_res;
    Around s = around(f, uv * f.res, first, size);
    float3 way = motion_at(s.front);
    float2 pu = uv + way.xy;
    bool ok = (pc.fresh & NO_PICTURE) == 0 && all(pu > 0) && all(pu < 1);
    if (ok && (pc.fresh & NO_DEPTH) == 0) ok = !uncovered(f, uv, pu, s.z, way.z);
    if (!ok) {
        make(id.xy, float4(max(itm(rgb(lerp(s.sharp, s.mean, saturate(1.2 - s.best)))), float3(0)), s.best));
        return;
    }
    float4 h = max(old_at(pu, f.out_res), float4(0));
    float speed = length((pu - uv) * f.out_res), wide = lerp(1.5, 1., saturate(speed / 12));
    float3 lo = max(s.mean - s.spread * wide, s.lo), hi = min(s.mean + s.spread * wide, s.hi);
    float3 mid = (lo + hi) * .5, half_ = (hi - lo) * .5 + 1e-4, hc = ycc(tm(h.rgb)), v = hc - mid;
    float out_by = max(abs(v.x / half_.x), max(abs(v.y / half_.y), abs(v.z / half_.z)));
    if (out_by > 1) hc = mid + v / out_by;
    float n = min(h.a, lerp(24., 10., saturate(speed / 30)));
    float a = saturate(s.best / (n * .55 + s.best));
    if (out_by > 1) a = max(a, .07 * s.best);
    float3 now = lerp(s.sharp, s.mean, saturate((a - .4) * 1.6) * saturate(1.2 - s.best));
    float3 c = itm(rgb(lerp(hc, now, a)));
    make(id.xy, float4(select(c >= 0, min(c, float3(F16_MOST)), float3(0)), min(n + s.best, 40)));
}

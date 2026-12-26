#define RASTER
#include "common.slang"
#include "math.slang"
#include "raster_close.slang"

struct Push {
    Ref<Frame> f;
    uint2 size;
    uint depth;
    uint one;
    uint two;
};
PASS(Push);

#ifdef WEB
[[vk::binding(0, 2)]] Texture2D<float> DEPTH;
[[vk::binding(1, 2)]] Texture2D<float4> ONE;
[[vk::binding(2, 2)]] Texture2D<float4> TWO;
[[vk::binding(3, 2)]] [format("rgba8")] WTexture2D<float4> ONE_MADE;
[[vk::binding(4, 2)]] [format("rgba8")] WTexture2D<float4> TWO_MADE;
float depth_at(int2 px) { return DEPTH.Load(int3(px, 0)); }
float4 one_at(int2 px) { return ONE.Load(int3(px, 0)); }
float4 two_at(int2 px) { return TWO.Load(int3(px, 0)); }
void make_one(uint2 px, float4 c) { ONE_MADE.Store(px, c); }
void make_two(uint2 px, float4 c) { TWO_MADE.Store(px, c); }
#else
float depth_at(int2 px) { return T2[pc.depth].Load(int3(px, 0)).x; }
float4 one_at(int2 px) { return T2[pc.one].Load(int3(px, 0)); }
float4 two_at(int2 px) { return T2[pc.two].Load(int3(px, 0)); }
void make_one(uint2 px, float4 c) { RW[pc.one][px] = c; }
void make_two(uint2 px, float4 c) { RW[pc.two][px] = c; }
#endif

static const float REACH = .8, REACH_FAR = .03, MOST = 96, END = 300, TOUCH_END = 60;
static const uint SIDES = 2, STEPS = 4, TOUCHES = 6;

struct Eye {
    float3 first, across, down;
    float2 texel;
    int2 last;
    float near;
};
Eye eye_of(Scene f) {
    Eye e;
    e.first = mul(f.inv_vp, float4(-1, -1, 0, 1)).xyz;
    e.across = mul(f.inv_vp, float4(2, 0, 0, 0)).xyz;
    e.down = mul(f.inv_vp, float4(0, 2, 0, 0)).xyz;
    e.texel = f.res_inv;
    e.last = int2(f.res) - 1;
    e.near = f.near;
    return e;
}
float3 seen(Eye e, int2 px) {
    px = clamp(px, int2(0), e.last);
    float2 uv = (float2(px) + .5) * e.texel;
    return (e.first + e.across * uv.x + e.down * uv.y) * (e.near / max(depth_at(px), 1e-6));
}
float3 flatter(float3 a, float3 mid, float3 b) {
    float3 before = mid - a, after = b - mid;
    float x = dot(before, before), y = dot(after, after);
    return x == 0 || (y > 0 && y < x) ? after : before;
}
float angle(float c) {
    float x = abs(c), a = (-.156583 * x + PI * .5) * sqrt(max(1 - x, 0));
    return c >= 0 ? a : PI - a;
}

float horizon(Eye e, int2 px, float2 way, float2 size, float3 p, float3 v, float low, float j) {
    float best = low;
    for (uint k = 0; k < STEPS; k++) {
        float s = sq((k + j) / STEPS);
        float3 d = seen(e, px + int2(round(way * size.x * s + sign(way) * .8))) - p;
        float far2 = dot(d, d);
        if (far2 < 1e-8) continue;
        best = max(best, lerp(low, dot(d, v) / sqrt(far2), saturate(1.4 - 1.4 * far2 / sq(size.y))));
    }
    return best;
}
float open_share(Eye e, int2 px, float3 p, float3 n, float3 v, float2 size, float2 noise) {
    float3 right = normalize(e.across), down = normalize(e.down);
    float sum = 0;
    for (uint k = 0; k < SIDES; k++) {
        float a = (k + noise.x) * PI / SIDES;
        float2 way = float2(cos(a), sin(a));
        float3 d = right * way.x + down * way.y, o = d - v * dot(d, v), axis = normalize(cross(o, v));
        float3 m = n - axis * dot(n, axis);
        float len = max(length(m), 1e-4), c = saturate(dot(m, v) / len), g = angle(c) * (dot(o, m) < 0 ? -1 : 1);
        float s = sin(g), up = horizon(e, px, way, size, p, v, -s, noise.y);
        float under = horizon(e, px, -way, size, p, v, s, noise.y);
        float h0 = -angle(under), h1 = angle(up);
        sum += len * (2 * c + 2 * (h0 + h1) * s - cos(2 * h0 - g) - cos(2 * h1 - g)) * .25;
    }
    return saturate(sum / SIDES);
}
float touched(Scene f, Eye e, float3 p, float3 n, float w, float j) {
    if (w > TOUCH_END || dot(n, f.sun_dir) <= 0 || !any(f.sun_color > 0)) return 1;
    float len = min(.06 + w * .025, .7);
    float3 a = f.cam + p + n * w * .002;
    float4 from = mul(f.vp, float4(a, 1)), to = mul(f.vp, float4(a + f.sun_dir * len, 1));
    if (to.w < e.near * 2) return 1;
    for (uint k = 0; k < TOUCHES; k++) {
        float t = (k + .3 + j * .7) / TOUCHES;
        float4 q = lerp(from, to, t);
        float2 uv = q.xy / q.w * .5 + .5;
        if (any(uv <= 0) || any(uv >= 1)) return 1;
        float z = depth_at(int2(uv * f.res));
        if (z <= 0) continue;
        float over = q.w - e.near / z;
        if (over > w * .004 + .002 && over < len * .35 + .01) return smoothstep(.55, 1, t);
    }
    return 1;
}

[shader("compute")] [numthreads(8, 8, 1)]
void near_look(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    Scene f = scene(pc.f);
    int2 px = min(int2(id.xy) * 2, int2(f.res) - 1);
    float z = depth_at(px), w = f.near / max(z, 1e-6);
    if (z <= 0 || w > END) {
        make_one(id.xy, close_packed(float2(1), w));
        return;
    }
    Eye e = eye_of(f);
    float3 p = seen(e, px);
    float3 x = flatter(seen(e, px - int2(1, 0)), p, seen(e, px + int2(1, 0)));
    float3 y = flatter(seen(e, px - int2(0, 1)), p, seen(e, px + int2(0, 1)));
    float3 n = normalize(cross(x, y)), v = normalize(-p);
    if (dot(n, v) < 0) n = -n;
    uint2 q = id.xy & 3;
    float2 noise = float2((((q.x + q.y) & 3) << 2) + q.x, ((q.y - q.x) & 3) * 4 + 2) / 16;
    float wide = max(REACH, w * REACH_FAR), reach = min(wide * f.res.x / (length(e.across) * w), MOST);
    float open = reach > 1.5 ? open_share(e, px, p, n, v, float2(reach, wide), noise) : 1;
    float sun = touched(f, e, p, n, w, frac(noise.x + noise.y));
    float fade = 1 - smoothstep(END * .6, END, w);
    make_one(id.xy, close_packed(lerp(float2(1), float2(open, sun), fade), w));
}

float4 smooth_line(float4 row[5]) {
    float w[5];
    for (uint i = 0; i < 5; i++) w[i] = close_depth(row[i]);
    float a = w[1] - w[2], b = w[3] - w[2], tilt = abs(a) < abs(b) ? -a : b, sum = 0;
    float2 c = 0;
    for (uint k = 0; k < 5; k++) {
        float off = abs(w[k] - w[2] - tilt * (float(k) - 2)) / (w[2] * .02);
        float s = (k == 0 || k == 4 ? .5 : 1) * saturate(1.5 - off);
        c += row[k].xy * s;
        sum += s;
    }
    return float4(c / max(sum, 1e-3), row[2].zw);
}
[shader("compute")] [numthreads(8, 8, 1)]
void near_across(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    float4 row[5];
    for (int k = 0; k < 5; k++) row[k] = one_at(int2(clamp(int(id.x) + k - 2, 0, int(pc.size.x) - 1), id.y));
    make_two(id.xy, smooth_line(row));
}
[shader("compute")] [numthreads(8, 8, 1)]
void near_down(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    float4 row[5];
    for (int k = 0; k < 5; k++) row[k] = two_at(int2(id.x, clamp(int(id.y) + k - 2, 0, int(pc.size.y) - 1)));
    make_one(id.xy, smooth_line(row));
}

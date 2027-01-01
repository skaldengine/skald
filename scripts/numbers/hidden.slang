#include "depth_behind.slang"

static const float NEAR = .05;
static const float WALL = 10;
static const uint BALLS = 200;
static const uint POINTS = 48;
static const float2 RES = float2(1286, 724);
static const float2 SCALE = float2(.975, 1.732);
struct On {
    float *frame, *thing, *o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float4 dice(uint4 v) {
    v = v * 1664525u + 1013904223u;
    for (int k = 0; k < 2; k++) {
        v.x += v.y * v.w;
        v.y += v.z * v.x;
        v.z += v.x * v.y;
        v.w += v.y * v.z;
        v ^= v >> 16;
    }
    return float4(v >> 8) / 16777216;
}

struct Wall: IFarthest {
    float2 lo, hi, gap, shake;
    uint2 size;
    float2 eye_of(float2 pixel) { return pixel + .5 - shake; }
    bool stands(float2 from, float2 to) {
        float2 a = eye_of(from), b = eye_of(to);
        float left = ceil(gap.x + shake.x - .5), right = floor(gap.y + shake.x - .5);
        bool open = max(left, from.x) <= min(right, to.x);
        return all(a >= lo) && all(b <= hi) && !open;
    }
    float farthest(float2 uv, float mip) {
        float2 dots = float2(max(size >> uint(mip), 1)), p = uv * dots - .5, first = floor(p);
        float2 last = select(p > first, first + 1, first);
        first = clamp(first, 0, dots - 1);
        last = clamp(last, 0, dots - 1);
        return stands(floor(first / dots * RES), ceil((last + 1) / dots * RES) - 1) ? NEAR / WALL : 0;
    }
};

bool before(Wall d, float4 q, float r) {
    if (q.w <= r) return false;
    float2 uv = q.xy / q.w * .5 + .5, ext = r / sqrt(max(q.w * q.w - r * r, 1e-6)) * SCALE * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(d.size);
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    float z = min(min(d.farthest(lo, mip), d.farthest(hi, mip)),
        min(d.farthest(float2(lo.x, hi.y), mip), d.farthest(float2(hi.x, lo.y), mip)));
    return NEAR / max(q.w - r, NEAR) < z;
}
bool seen(Wall d, float3 c, float r) {
    if (c.z - r <= WALL) return true;
    float far2 = dot(c, c), part = 1 - r * r / far2;
    float3 side = normalize(cross(c, float3(0, 1, 0))), up = normalize(cross(side, c));
    for (uint k = 0; k < POINTS; k++) {
        float turn = float(k) * (6.2831853 / float(POINTS));
        float3 p = c * part + (side * cos(turn) + up * sin(turn)) * r * sqrt(part) * .9999;
        float2 pixel = floor((p.xy * SCALE / p.z * .5 + .5) * RES);
        if (any(pixel < 0) || any(pixel >= RES)) continue;
        float3 ray = float3((d.eye_of(pixel) / RES * 2 - 1) / SCALE, 1), off = cross(c, ray);
        if (dot(off, off) <= r * r * dot(ray, ray) && !d.stands(pixel, pixel)) return true;
    }
    return false;
}

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    Wall d;
    d.size = uint2(1024, 512);
    d.gap = float2(1, 0);
    d.lo = float2(540, 310) + float(id.y) * .37;
    d.hi = d.lo + float2(196, 99);
    if (id.x == 1) {
        d.lo = float2(900, 30);
        d.hi = float2(1283, 700) - float(id.y) * .37;
    }
    if (id.x == 2) {
        d.lo = -2;
        d.hi = RES + 2;
        d.gap = 643 + float(id.y) * .37 + float2(0, 1 + id.y % 5);
    }
    float then = 0, now = 0, wrong = 0;
    for (uint k = 0; k < BALLS; k++) {
        float4 a = dice(uint4(id.x, id.y, k, 1)), b = dice(uint4(id.x, id.y, k, 2));
        d.shake = b.zw - .5;
        float r = exp2(lerp(-7, id.x == 1 ? 1 : -1, a.w));
        float2 at = lerp(d.lo, d.hi, id.x == 2 ? float2(.5 + (a.x - .5) * .1, a.y) : a.xy * 1.1 - .05) / RES;
        float w = WALL + r * .8 + b.x * (id.x == 1 ? 8 : 1.5);
        float3 c = float3((at * 2 - 1) / SCALE * w, w);
        float4 q = float4(c.xy * SCALE, NEAR, w);
        bool hidden = ball_behind(d, q, r, SCALE, NEAR, d.size, 11);
        if (hidden && seen(d, c, r)) wrong++;
        if (before(d, q, r)) then++;
        if (hidden) now++;
    }
    on.o[(id.x * 101 + id.y) * 2] = then / BALLS;
    on.o[(id.x * 101 + id.y) * 2 + 1] = wrong > 0 ? -wrong : now / BALLS;
}

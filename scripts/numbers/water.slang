#include "water_hidden.slang"

static const float NEAR = .05;
static const float2 SLOPE = float2(.8, 1.42);
static const float3 EYE = float3(0, 2.2, 0);
static const float ROW = 22;
static const float ROW_END = 90;
static const float ROOF = 6;
struct On {
    uint64_t* f;
    uint64_t* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float2 on_screen(float3 p) { return (p - EYE).xy * SLOPE / -p.z * .5 + .5; }

struct Houses: IDepths {
    float2 lo, hi, gap;
    uint2 size;
    bool is_behind(float2 a, float2 b) {
        bool open = gap.y > gap.x && b.x > gap.x && a.x < gap.y;
        return a.x >= lo.x && b.x <= hi.x && b.y <= hi.y && !open;
    }
    float farthest(float2 uv, float mip) {
        float2 dots = max(float2(size) / exp2(mip), 1);
        float2 first = floor(uv * dots - .5);
        return is_behind(saturate(first / dots), saturate((first + 2) / dots)) ? NEAR / ROW : 0;
    }
};

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float s = id.y * .01;
    float3 mid = float3(0, .3, -40), half = float3(2 + 30 * s, .2, 7);
    Houses h;
    h.lo = max(on_screen(float3(-ROW_END, 0, -ROW)), 0);
    h.hi = min(on_screen(float3(ROW_END, ROOF, -ROW)), 1);
    h.gap = 0;
    h.size = uint2(1024, 512);
    if (id.x == 1) h.gap = float2(on_screen(float3(-.5, 0, -ROW)).x, on_screen(float3(.5, 0, -ROW)).x);
    if (id.x == 2) {
        h.hi.x = on_screen(float3(0, 0, -ROW)).x;
        mid.x = lerp(-30, 10, s);
        half.x = 8;
    }
    if (id.x == 3) mid.z = -12;
    float2 lo = 1, hi = 0;
    for (uint k = 0; k < 8; k++) {
        float2 uv = on_screen(mid + half * (float3(k & 1, k >> 1 & 1, k >> 2 & 1) * 2 - 1));
        lo = min(lo, uv);
        hi = max(hi, uv);
    }
    float2 c = SLOPE;
    float4x4 vp = { c.x, 0, 0, 0, 0, c.y, 0, -EYE.y * c.y, 0, 0, 0, NEAR, 0, 0, -1, 0 };
    Lens l = { vp, NEAR, 1 / float2(1288, 724), h.size, 11 };
    on.o[(id.x * 101 + id.y) * 2] = is_hidden(h, l, mid, half) ? 1 : 0;
    on.o[(id.x * 101 + id.y) * 2 + 1] = -mid.z - half.z > ROW && h.is_behind(saturate(lo), saturate(hi)) ? 1 : 0;
}

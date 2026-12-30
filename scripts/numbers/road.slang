#include "material_road.slang"

static const float2 CLOSE = float2(.003, .006);
static const float2 FAR = float2(.012, .12);
struct On {
    uint64_t* f;
    uint64_t* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

float3 cells(float2 p, float layer) {
    float2 i = floor(p);
    float4 c = float4(hash31(float3(i, layer)), hash31(float3(i + float2(1, 0), layer)),
        hash31(float3(i + float2(0, 1), layer)), hash31(float3(i + 1, layer)));
    return cell_slope(c, p - i);
}
float3 crack_at(float2 uv, out float3 a, out float3 b) {
    a = cells(uv * TAR_BEND, 3);
    b = cells(uv * TAR_BEND, 8);
    return cells(tar_place(uv, a.x, b.x), 31);
}
float height(float2 uv) {
    float3 a, b;
    return crack_at(uv, a, b).x - .5;
}
float tar(float2 uv, float2 px) {
    float3 a, b, n = crack_at(uv, a, b);
    return tar_near(n.x, .028, px) ? tar_line(n, a, b, .028, px) : 0;
}
float2 on_crack(float2 uv) {
    float was = height(uv);
    for (int k = 0; k < 4000; k++) {
        float now = height(uv + float2(0, .02));
        if (was * now <= 0) break;
        uv.y += .02;
        was = now;
    }
    float lo = 0, hi = .02;
    for (int k = 0; k < 12; k++) {
        float mid = (lo + hi) * .5;
        if (was * height(uv + float2(0, mid)) <= 0)
            hi = mid;
        else
            lo = mid;
    }
    return uv + float2(0, hi);
}
float steep(float2 uv) {
    const float2 E = float2(.002, 0);
    return length(float2(height(uv + E) - height(uv - E), height(uv + E.yx) - height(uv - E.yx))) / .004;
}
float2 across(float2 uv, float2 px) {
    float2 best = 9;
    for (int k = 0; k < 12; k++) {
        float2 way;
        sincos(k * PI / 12, way.y, way.x);
        float wide = 0, sum = 0;
        for (int side = -1; side < 2; side += 2) {
            bool on_it = true;
            for (int s = 0; s < 300; s++) {
                float t = tar(uv + way * (s + .5) * .002 * side, px);
                on_it = on_it && t > .5;
                if (t <= 0) break;
                wide += on_it ? .002 : 0;
                sum += t * .002;
            }
        }
        best = min(best, float2(wide, sum));
    }
    return best;
}
[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    float2 at = on_crack(float2(id.y * .37 - 18, id.y * 7.3));
    if (id.x == 1)
        for (int k = 1; k < 30; k++) {
            float2 more = on_crack(float2(id.y * .37 - 18 + k * .61, id.y * 7.3 + k * 11.7));
            if (steep(more) < steep(at)) at = more;
        }
    float2 seen = across(at, id.x == 2 ? FAR : CLOSE);
    on.o[(id.x * 101 + id.y) * 2] = id.x == 2 ? seen.y : seen.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = id.x == 2 ? across(at, CLOSE).y : tar(at, CLOSE);
}

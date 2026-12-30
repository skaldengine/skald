#include "common.slang"
#include "water_hidden.slang"

struct Stretch {
    float3 mid;
    uint piece;
    float3 half;
    uint pad;
};
struct CoverPush {
    Frame* f;
    Stretch* all;
    uint* args;
    uint count;
    uint hzb;
    uint2 hzb_size;
    uint hzb_mips;
    uint pad;
};
[[vk::push_constant]] CoverPush cv;
static const uint WHOLE = 3;

struct Pyramid: IDepths {
    float farthest(float2 uv, float mip) { return T2[cv.hzb].SampleLevel(S_MIN, uv, mip).x; }
};

bool is_covered(Stretch s) {
    Frame* f = cv.f;
    Lens l = { f->vp, f->near, f->res_inv, cv.hzb_size, cv.hzb_mips };
    return is_hidden(Pyramid(), l, s.mid, s.half);
}

[shader("compute")] [numthreads(64, 1, 1)]
void water_cover(uint3 id: SV_DispatchThreadID) {
    if (id.x >= cv.count) return;
    Stretch s = cv.all[id.x];
    if (is_covered(s)) return;
    for (uint k = 0; k < WHOLE; k++) InterlockedMax(cv.args[k * 4], cv.args[k * 4 + 3]);
    InterlockedMax(cv.args[(WHOLE + s.piece) * 4 + 1], 1);
}

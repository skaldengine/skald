#include "common.slang"
#include "mirror_way.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const float SKY = 5e4, SURE = .1, UNSURE = 1e3;

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    bool dark = id.x == 0, tree = id.x == 2, unsure = id.x == 3, line = id.x == 4;
    float4 own = float4(1, 0, SURE, dark || tree ? 30 : SKY), beside = float4(2, 0, SURE, dark || tree ? SKY : 30);
    if (unsure) beside.z = UNSURE;
    Around a = NOTHING;
    for (int i = 0; i < 9; i++) {
        bool there = i == 1 + int(id.y % 8);
        bool low = there != (dark || tree);
        a.add(float3(low ? .1 : 1), there ? beside : own, line && there ? .3 : 1);
    }
    on.o[(id.x * 101 + id.y) * 2] = a.way.x;
    on.o[(id.x * 101 + id.y) * 2 + 1] = a.shaded() ? 0 : lum(a.light);
}

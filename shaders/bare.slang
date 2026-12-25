#include "common.slang"

struct Save {
    uint src, dst;
    uint2 size;
};
[[vk::push_constant]] Save pc;

[shader("compute")] [numthreads(8, 8, 1)]
void bare(uint3 id: SV_DispatchThreadID) {
    if (all(id.xy < pc.size)) RW[pc.dst][id.xy] = T2[pc.src].Load(int3(id.xy, 0)).x;
}

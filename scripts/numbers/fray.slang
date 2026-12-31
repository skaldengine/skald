#include "cluster_fray.slang"

struct On {
    Frame* f;
    Instance* i;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

static const int SIDE = 60, CARDS = 40;

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    bool rows = id.x == 1;
    float more = rows ? FRAY_MOST : id.y / 100.0 * FRAY_MOST, shown = 0, widest = 0;
    for (int n = 0; n < CARDS; n++)
        for (int y = 0; y < (rows ? 1 : SIDE); y++) {
            float run = 0;
            for (int x = 0; x < SIDE; x++) {
                float2 at = float2((x + .5) / SIDE, rows ? (id.y + .5) / 101 : (y + .5) / SIDE);
                bool gap = fray_gap(float4(at.x * 2 - 1, at.y, fray_depth(more), n * 3.71 + 100));
                shown += gap ? 0 : 1;
                run = gap ? 0 : run + 1.0 / SIDE;
                widest = max(widest, run);
            }
        }
    uint at = (id.x * 101 + id.y) * 2;
    on.o[at] = shown / (CARDS * SIDE * (rows ? 1 : SIDE)) * (1 + more);
    on.o[at + 1] = widest * (1 + more);
}

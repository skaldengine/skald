#include "math.slang"
#include "mirrored.slang"

struct On {
    Frame* f;
    Air* a;
    float* o;
};
[[vk::push_constant]] ConstantBuffer<On> on;

[shader("compute")]
[numthreads(1, 1, 1)]
void numbers(uint3 id: SV_DispatchThreadID) {
    static const float MOVED[3] = { 0, 3, 40 };
    float bright = id.y * .01, share = .1, wide = share * (1 - share);
    on.o[(id.x * 101 + id.y) * 2] = outdated(abs(bright - share), wide, .0005, bright + share, MOVED[id.x]);
    on.o[(id.x * 101 + id.y) * 2 + 1] = outdated(bright, 0, 0, bright, MOVED[id.x]);
}

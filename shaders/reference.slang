// Vorbild für Vergleiche (`quality.reference`): Statt zu entrauschen das Licht aller Bilder mitteln, seit die Kamera
// steht.
#include "common.slang"

struct Push {
    Frame* f;
    uint diff, spec, sun, sum_diff, sum_spec, sum_sun, out_diff, out_spec, out_sun;
    uint n; // so viele Bilder stecken schon im Mittel
};
[[vk::push_constant]] Push pc;

void mean(uint2 px, uint noisy, uint sum, uint dst) {
    float4 c = T2[noisy].Load(int3(px, 0));
    if (pc.n > 0) c = lerp(rw_load(sum, px), c, 1.0 / (pc.n + 1));
    RW[sum][px] = c;
    RW[dst][px] = c;
}
[shader("compute")] [numthreads(8, 8, 1)]
void gather(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.f->res)) return;
    mean(id.xy, pc.diff, pc.sum_diff, pc.out_diff);
    mean(id.xy, pc.spec, pc.sum_spec, pc.out_spec);
    mean(id.xy, pc.sun, pc.sum_sun, pc.out_sun);
}

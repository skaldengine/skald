// Vorbild für Vergleiche (`quality.reference`): Statt zu entrauschen das Licht aller Bilder mitteln, seit die Kamera
// steht.
#include "common.slang"

struct Push {
    Frame* f;
    uint noisy[3];
    uint sum[3];
    uint dst[3];
    uint n; // so viele Bilder stecken schon im Mittel
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void gather(uint3 id: SV_DispatchThreadID) {
    if (any(float2(id.xy) >= pc.f->res)) return;
    for (uint k = 0; k < 3; k++) {
        float4 c = T2[pc.noisy[k]].Load(int3(id.xy, 0));
        if (pc.n > 0) c = lerp(RW[pc.sum[k]][id.xy], c, 1.0 / (pc.n + 1));
        RW[pc.sum[k]][id.xy] = c;
        RW[pc.dst[k]][id.xy] = c;
    }
}

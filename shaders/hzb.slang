// Tiefenpyramide: jede Stufe hält den fernsten Wert, damit die Auswahl Verdecktes schnell erkennt.
#include "common.slang"

struct HzbPush {
    uint src;
    uint dst;
    uint2 size;
    uint first;
    uint2 src_size;
};
[[vk::push_constant]] HzbPush hz;

[shader("compute")] [numthreads(8, 8, 1)]
void hzb(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= hz.size)) return;
    float z;
    if (hz.first != 0) {
        // Erste Stufe ist eine Zweierpotenz: alle überdeckten Pixel zählen, sonst entstehen Löcher
        int2 a = int2(floor(float2(id.xy) * float2(hz.src_size) / float2(hz.size)));
        int2 b = min(int2(ceil(float2(id.xy + 1) * float2(hz.src_size) / float2(hz.size))), int2(hz.src_size));
        z = 1;
        for (int y = a.y; y < b.y; y++)
            for (int x = a.x; x < b.x; x++) z = min(z, T2[hz.src].Load(int3(x, y, 0)).x);
    } else {
        int2 p = int2(id.xy) * 2;
        z = min(
            min(rw_load(hz.src, p).x, rw_load(hz.src, p + int2(1, 0)).x),
            min(rw_load(hz.src, p + int2(0, 1)).x, rw_load(hz.src, p + 1).x));
    }
    RW[hz.dst][id.xy] = z;
}

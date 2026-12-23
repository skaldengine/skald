// Ein Formziel mit seiner Stärke auf die Summe der Figur addieren. Alle aktiven Ziele laufen gleichzeitig, deshalb
// in Festkomma und atomar. Aufbau der Einträge: crates/skald-asset/src/mesh/morph.rs
#include "face.slang"

struct MorphPush {
    uint3* data;
    int* sum;
    float reach;
    float weight;
    uint count;
    uint pad;
};
[[vk::push_constant]] MorphPush mo;

/// Zahl mit Vorzeichen aus `bits` Bits ab `at`, −1..1
float part(uint w, uint at, uint bits) {
    return float(int(w << (32 - bits - at)) >> (32 - bits)) / ((1 << (bits - 1)) - 1);
}

[shader("compute")] [numthreads(64, 1, 1)]
void morph(uint3 id: SV_DispatchThreadID) {
    if (id.x >= mo.count) return;
    uint3 w = mo.data[id.x];
    float3 p = float3(part(w.y, 0, 16), part(w.y, 16, 16), part(w.z, 0, 12)) * mo.reach;
    float3 n = float3(part(w.x, 22, 10), part(w.z, 12, 10), part(w.z, 22, 10)) * 2;
    int3 a = int3(round(p * mo.weight * FACE_ONE)), b = int3(round(n * mo.weight * FACE_ONE));
    int* s = mo.sum + (w.x & 0x3fffff) * 6;
    InterlockedAdd(s[0], a.x);
    InterlockedAdd(s[1], a.y);
    InterlockedAdd(s[2], a.z);
    InterlockedAdd(s[3], b.x);
    InterlockedAdd(s[4], b.y);
    InterlockedAdd(s[5], b.z);
}

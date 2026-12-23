// Stoff: Jede Ecke liegt auf einem Dreieck des Rechennetzes. Dessen Punkte drehen sich mit, deshalb behalten auch
// Säume, Stickereien und die Dicke des Stoffs ihre Form.
#include "common.slang"
#include "math.slang"

struct Thread {
    uint vertex;
    /// Drei Punkte zu je 16 Bit, danach die Nummer des Dreiecks
    uint k01;
    uint k2t;
    uint weights;
};
struct DrapePush {
    Vertex* src;
    Thread* threads;
    float4* bones;
    float4* prev;
    uint* torn;
    SkinnedVertex* dst;
    uint count;
    uint pad;
};
[[vk::push_constant]] DrapePush sk;

float3 turn(float4 q, float3 v) { return v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
/// Lage nach einem Punkt: Drehung, Verschiebung als dualer Teil, Größe
float3 move(float4* b, uint k, float3 v) {
    float4 r = b[k * 3], d = b[k * 3 + 1];
    return turn(r, v * b[k * 3 + 2].x) + 2 * (r.w * d.xyz - d.w * r.xyz + cross(r.xyz, d.xyz));
}

[shader("compute")] [numthreads(64, 1, 1)]
void drape(uint3 id: SV_DispatchThreadID) {
    if (id.x >= sk.count) return;
    Thread t = sk.threads[id.x];
    Vertex v = sk.src[t.vertex];
    uint3 k = uint3(t.k01 & 0xffff, t.k01 >> 16, t.k2t & 0xffff);
    float3 w = unpack_u8(t.weights).xyz;
    w /= max(w.x + w.y + w.z, 1e-4);
    SkinnedVertex o;
    float3 n0 = unpack_n(v.normal), t0 = unpack_n(v.tangent & ~1u), n = 0, g = 0;
    o.pos = 0;
    o.prev = 0;
    for (int i = 0; i < 3; i++) {
        o.pos += move(sk.bones, k[i], v.pos) * w[i];
        o.prev += move(sk.prev, k[i], v.pos) * w[i];
        n += turn(sk.bones[k[i] * 3], n0) * w[i];
        g += turn(sk.bones[k[i] * 3], t0) * w[i];
    }
    uint tri = t.k2t >> 16;
    // Dreiecke mit einer Ecke im Nichts zeichnet niemand, und das Raytracing überspringt sie laut Vorschrift
    if (sk.torn != nullptr && (sk.torn[tri / 32] >> (tri % 32) & 1) != 0) o.pos = asfloat(0x7fc00000u);
    o.normal = pack_n(normalize(n + n0 * 1e-6));
    o.tangent = (pack_n(normalize(g + t0 * 1e-6)) & ~1u) | (v.tangent & 1);
    sk.dst[t.vertex] = o;
}

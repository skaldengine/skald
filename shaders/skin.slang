// Skelett-Verformung: Ecken einer Figur mit ihren Knochen bewegen, für dieses und das letzte Bild.
#include "common.slang"
#include "math.slang"

struct Skin {
    uint joints;
    uint weights;
};
struct SkinPush {
    Vertex* src;
    Skin* skin;
    float4* bones;
    float4* prev;
    SkinnedVertex* dst;
    Face* face;
    uint count;
    uint first;
};
[[vk::push_constant]] SkinPush sk;

/// Je Knochen: Drehung, dualer Teil (Verschiebung), Größe. Anders als gemischte Matrizen verlieren gedrehte Gelenke
/// damit kein Volumen.
struct Dq {
    float4 r;
    float4 d;
    float s;
};
/// Bis zu vier Knochen nach Gewicht mischen
Dq mix_bones(float4* b, uint joints, float4 w) {
    Dq o;
    o.r = 0;
    o.d = 0;
    o.s = 0;
    float4 first = b[(joints & 255) * 3];
    for (int k = 0; k < 4; k++) {
        uint j = (joints >> (8 * k) & 255) * 3;
        float4 r = b[j];
        float g = w[k] * (dot(r, first) < 0 ? -1 : 1);
        o.r += r * g;
        o.d += b[j + 1] * g;
        o.s += b[j + 2].x * w[k];
    }
    float l = 1 / max(length(o.r), 1e-6);
    o.r *= l;
    o.d *= l;
    return o;
}
float3 turn(float4 q, float3 v) { return v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
float3 move(Dq q, float3 v) {
    return turn(q.r, v * q.s) + 2 * (q.r.w * q.d.xyz - q.d.w * q.r.xyz + cross(q.r.xyz, q.d.xyz));
}

[shader("compute")] [numthreads(64, 1, 1)]
void skin(uint3 id: SV_DispatchThreadID) {
    if (id.x >= sk.count) return;
    Vertex v = sk.src[id.x];
    Skin s = sk.skin[id.x];
    float4 w = unpack_u8(s.weights);
    w /= max(dot(w, float4(1)), 1e-4);
    Dq a = mix_bones(sk.bones, s.joints, w);
    float3 n = unpack_n(v.normal), then = v.pos;
    if (sk.face != nullptr) {
        float2x3 m = face_move(sk.face->slot, sk.face->now, id.x);
        then += face_move(sk.face->slot, sk.face->prev, id.x)[0];
        v.pos += m[0];
        n = normalize(n + m[1]);
    }
    SkinnedVertex o;
    o.pos = move(a, v.pos);
    if (sk.first != 0)
        o.prev = o.pos;
    else
        o.prev = move(mix_bones(sk.prev, s.joints, w), then);
    o.normal = pack_n(turn(a.r, n));
    o.tangent = (pack_n(turn(a.r, unpack_n(v.tangent & ~1u))) & ~1u) | (v.tangent & 1);
    sk.dst[id.x] = o;
}

// Skelett-Verformung: Ecken einer Figur mit ihren Knochen bewegen, für dieses und das letzte Bild.
#include "common.slang"
#include "math.slang"

struct Skin {
    uint joints;
    uint weights;
};
/// Was Haare wehen lässt: Wind in m/s, Zeit jetzt und im letzten Bild, dazwischen `dt` Sekunden
struct Fur {
    float3 wind;
    float now;
    float before;
    float dt;
};
struct SkinPush {
    Vertex* src;
    Skin* skin;
    float4* bones;
    float4* prev;
    SkinnedVertex* dst;
    Fur* fur; // 0 = nichts weht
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

/// Haarspitzen folgen Wind und Fahrtwind, Böen laufen als Wellen über das Fell. p: Ort, v: sein Tempo,
/// a: 1 = Spitze eines 10 cm langen Haars
float3 blow(float3 wind, float t, float3 p, float3 v, float a) {
    float g = sin(dot(p, float3(7.1, 3.3, 5.7)) - t * 5.3) + .6 * sin(dot(p, float3(-13, 9, 17)) - t * 8.9);
    float3 side = float3(sin(p.z * 31 + t * 7.7), .5 * sin(p.x * 27 + t * 6.1), sin(p.y * 29 + t * 9.3));
    float3 pull = wind * .16 * (1 + .5 * g) - v * .055;
    float l = length(pull);
    pull *= min(1, .75 / max(l, 1e-4));
    return (pull + side * min(l, .5) * .2) * a * .1;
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
    float hair = float(v.color >> 24) / 255;
    if (sk.fur != nullptr && hair > 0) {
        Fur* u = sk.fur;
        float3 go = (o.pos - o.prev) / u->dt;
        o.pos += blow(u->wind, u->now, o.pos, go, hair * a.s);
        o.prev += blow(u->wind, u->before, o.prev, go, hair * a.s);
    }
    o.normal = pack_n(turn(a.r, n));
    o.tangent = (pack_n(turn(a.r, unpack_n(v.tangent & ~1u))) & ~1u) | (v.tangent & 1);
    sk.dst[id.x] = o;
}

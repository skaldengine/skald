// Einen Baum aus vielen Richtungen aufnehmen: Strahlen gegen seine Strahlennetze, in einer eigenen kleinen Welt. Je
// Aufruf ein Bild des Bogens. `f` ist eine Abschrift der Rahmendaten, in der `instances` auf die Teile dieses Netzes
// zeigt
#include "portrait_types.slang"
#include "rays.slang"

struct Push {
    Frame* f;
    uint64_t world;
    float4 ball;
    uint color;
    uint shape;
    uint inner;
    uint pic;
};
[[vk::push_constant]] Push pc;

/// Strahlen je Kante eines Bildpunkts
static const uint FINE = 4;

struct Leaf {
    float3 color, n;
    float open, sss, laid, up, t;
};
/// Was dort als Erstes steht. t < 0: nichts
Leaf leaf_at(Frame* f, float3 o, float3 d, float tmax, float foot) {
    Leaf l = {};
    l.t = -1;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = 0;
    r.TMax = tmax;
    q.TraceRayInline(RaytracingAccelerationStructure(pc.world), RAY_FLAG_NONE, 0xff, r);
    WALK(q, f)
    if (q.CommittedStatus() == COMMITTED_NOTHING) return l;
    Instance* i = f->instances + q.CommittedInstanceID();
    Mesh* m = f->meshes + i->mesh;
    float2 bc = q.CommittedTriangleBarycentrics();
    float3 w = float3(1 - bc.x - bc.y, bc);
    uint4 ix = ray_tri(i, m, q.CommittedPrimitiveIndex());
    Point a = ray_point(i, m, ix.x), b = ray_point(i, m, ix.y), c = ray_point(i, m, ix.z);
    Material mt = f->materials[i->materials[ix.w]];
    float4 vc = unpack_u8(a.color) * w.x + unpack_u8(b.color) * w.y + unpack_u8(c.color) * w.z;
    float3 p = a.pos * w.x + b.pos * w.y + c.pos * w.z, an = abs(a.normal);
    // Wie hit_at in trace.slang
    float2 uv = (mt.flags & M_UV_A) != 0 ? a.uv * w.x + b.uv * w.y + c.uv * w.z
        : an.x > an.y && an.x > an.z     ? float2(p.z, -p.y)
        : an.y > an.z                    ? p.xz
                                         : float2(p.x, -p.y);
    l.color = mt.a.tint.rgb;
    if ((mt.flags & M_PLAIN) == 0) {
        float level = clamp(log2(max(foot * mt.a.tile * tex_size(mt.a.base), 1)), 0, 9);
        l.color *= T2[NonUniformResourceIndex(mt.a.base)].SampleLevel(S_REPEAT, uv * mt.a.tile, level).rgb;
    }
    l.color *= lerp(.82, 1.18, vc.b);
    l.n = normalize(a.normal * w.x + b.normal * w.y + c.normal * w.z);
    // Ein Blatt ohne eigene Rückseite behält seine Normale, auch von unten gesehen: so auch das Netz in material.slang
    if ((mt.flags & M_TWO_SIDED) != 0 && dot(l.n, d) > 0) l.n = -l.n;
    l.open = vc.r;
    l.sss = mt.sss;
    l.laid = vc.g;
    // So weit zeigt es nach oben und ins Freie, wie `up` in foliage_snow
    l.up = saturate(l.n.y + (vc.r - 1) * .4);
    l.t = q.CommittedRayT();
    return l;
}

[shader("compute")] [numthreads(8, 8, 1)]
void bake(uint3 id: SV_DispatchThreadID) {
    float3 z = portrait_dir(pc.pic), x, y;
    basis(z, x, y);
    float wide = pc.ball.w * PORTRAIT_WIDE, foot = 2 * wide / float(PORTRAIT_EDGE * FINE);
    float3 color = 0, shape = 0;
    float deep = 0, open = 0, sss = 0, hits = 0;
    float2 snow = 0;
    [loop]
    for (uint k = 0; k < FINE * FINE; k++) {
        float2 q = (float2(id.xy) + (float2(k % FINE, k / FINE) + .5) / float(FINE)) / float(PORTRAIT_EDGE) * 2 - 1;
        Leaf l = leaf_at(pc.f, pc.ball.xyz + (x * q.x + y * q.y + z) * wide, -z, 2 * wide, foot);
        if (l.t < 0) continue;
        hits += 1;
        color += l.color;
        shape += l.n * .5 + .5;
        deep += saturate(1 - l.t / (2 * wide));
        open += l.open;
        sss += l.sss;
        snow += float2(l.laid, l.up);
    }
    float all = float(FINE * FINE);
    // Speicherbilder kennen kein sRGB: hier von Hand
    float3 c = saturate(color / all);
    c = select(c <= .0031308, c * 12.92, 1.055 * pow(max(c, 1e-5), 1 / 2.4) - .055);
    uint2 at = uint2(pc.pic % PORTRAIT_SIDE, pc.pic / PORTRAIT_SIDE) * PORTRAIT_EDGE + id.xy;
    RW[pc.color][at] = float4(c, hits / all);
    RW[pc.shape][at] = float4(shape / all, deep / all);
    RW[pc.inner][at] = float4(open / all, saturate(sss / all), snow / all);
}

// Zusätze des Editors im fertigen Bild: Umrisse der Auswahl, Raster, und welches Ding wo liegt.
#include "cluster.slang"
#include "view.slang"

/// Belegung von `ids` in frame/pipes.rs
struct PickPush {
    Frame* f;
    uint2* visible; // je Cluster: Ding, Cluster
    uint* answer; // Kopf aus 16 Zahlen, danach ein Bit je Ding
    uint vis, depth;
    uint2 from, to, at;
};
[[vk::push_constant]] PickPush pk;

/// Nummer des Dings + 1, 0 = Himmel
uint thing(Frame* f, uint2* visible, uint vis, int2 px) {
    uint n = TU[vis].Load(int3(px, 0));
    if (n == 0) return 0;
    // Dahinter stehen die Kopien aus Feldern, die gehören keinem einzelnen Ding
    uint t = thing_at(visible, n);
    return t < f->instance_count ? t + 1 : 0;
}
float3 spot(int2 px) {
    float z = T2[pk.depth].Load(int3(px, 0)).r;
    return world_of(pk.f, (float2(px) + .5) * pk.f->res_inv, z);
}
/// Aus zwei Nachbarn der auf derselben Fläche
float3 edge(int2 px, int2 d) {
    float3 m = spot(px), a = spot(px + d) - m, b = m - spot(px - d);
    return dot(a, a) < dot(b, b) ? a : b;
}

[shader("compute")]
[numthreads(8, 8, 1)]
void pick(uint3 id: SV_DispatchThreadID) {
    uint2 px = pk.from + id.xy;
    if (any(px > pk.to)) return;
    uint t = thing(pk.f, pk.visible, pk.vis, px);
    if (t > 0) InterlockedOr(pk.answer[16 + (t - 1) / 32], 1u << ((t - 1) % 32));
    if (any(px != pk.at)) return;
    pk.answer[0] = t;
    if (T2[pk.depth].Load(int3(px, 0)).r <= 0) return;
    float3 p = spot(px), n = normalize(cross(edge(px, int2(0, 1)), edge(px, int2(1, 0))) + 1e-12);
    if (dot(n, pk.f->cam - p) < 0) n = -n;
    pk.answer[1] = 1;
    for (uint i = 0; i < 3; i++) {
        pk.answer[2 + i] = asuint(p[i]);
        pk.answer[5 + i] = asuint(n[i]);
    }
}

struct MaskPush {
    Frame* f;
    uint2* visible;
    uint* marks; // je Ding: 1 gewählt, 2 zuletzt gewählt, 4 unter der Maus, 8 von einem Agenten geändert
    uint vis, old, dst;
    uint2 size;
    float keep;
};
[[vk::push_constant]] MaskPush mk;

float4 marked(int2 px) {
    uint t = thing(mk.f, mk.visible, mk.vis, clamp(px, 0, int2(mk.f->res) - 1));
    if (t == 0) return 0;
    uint m = mk.marks[t - 1];
    return float4((uint4(m) >> uint4(0, 1, 2, 3)) & 1);
}

[shader("compute")]
[numthreads(8, 8, 1)]
void mask(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= mk.size)) return;
    // Das Bild der Dreiecke wandert mit dem Versatz der Kantenglättung, der Umriss soll stehen
    float2 q = (float2(id.xy) + .5) / mk.size * mk.f->res + mk.f->jitter - .5;
    int2 b = int2(floor(q));
    float2 k = q - b;
    float4 m = lerp(lerp(marked(b), marked(b + int2(1, 0)), k.x),
                    lerp(marked(b + int2(0, 1)), marked(b + int2(1, 1)), k.x), k.y);
    if (mk.keep > 0) m = lerp(m, T2[mk.old].Load(int3(id.xy, 0)), mk.keep);
    RW[mk.dst][id.xy] = m;
}

struct TopPush {
    Frame* f;
    uint mask, depth;
    uint outline;
    uint axis;
    float at;
    float cell;
    float strength;
    float width;
};
[[vk::push_constant]] TopPush tp;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
};
[shader("vertex")]
V vs(uint i: SV_VertexID) {
    V o;
    o.uv = float2((i << 1) & 2, i & 2);
    o.pos = float4(o.uv * 2 - 1, 0, 1);
    return o;
}

float4 over(float4 a, float4 b) { return b + a * (1 - b.a); }

/// Linien im Abstand `s`, einen Punkt breit. `d`: Schritt je Punkt
float lines(float2 p, float2 d, float s) {
    float2 g = abs(frac(p / s - .5) - .5) / max(d / s, 1e-6);
    return max(1 - saturate(g.x), 1 - saturate(g.y));
}
float4 raster(float2 uv) {
    uv += tp.f->jitter * tp.f->res_inv;
    float3 ray = ray_dir(tp.f, uv), cam = tp.f->cam;
    uint a = tp.axis, u = a == 0 ? 2 : 0, v = a == 1 ? 2 : 1;
    float t = (tp.at - cam[a]) / (abs(ray[a]) < 1e-6 ? 1e-6 : ray[a]);
    float3 p = cam + ray * t;
    float2 q = float2(p[u], p[v]), d = max(fwidth(q), 1e-6);
    float z = T2[tp.depth].SampleLevel(S_POINT, uv, 0).r;
    float far = z > 0 ? distance(world_of(tp.f, uv, z), cam) : 1e9;
    float seen = 1 - smoothstep(0, .02 + far * .004, t - far);
    if (t <= 0 || seen <= 0) return 0;
    // Je weiter weg, desto gröber: drei Stufen, die ineinander übergehen
    float level = max(0, log10(max(d.x, d.y) * 9 / tp.cell)), k = frac(level), s = tp.cell * pow(10, floor(level));
    float fine = max(lines(q, d, s) * .30 * (1 - k), lines(q, d, s * 10) * lerp(.55, .30, k));
    float l = max(fine, lines(q, d, s * 100) * .55);
    float facing = saturate(abs(ray[a]) * 6);
    float4 c = float4(.72, .80, .92, 1) * l * facing;
    static const float3 AXES[3] = { float3(.94, .30, .36), float3(.55, .82, .30), float3(.30, .57, 1) };
    float2 w = saturate(1.6 - abs(q) / d);
    c = over(c, float4(AXES[u], 1) * w.y * .9);
    c = over(c, float4(AXES[v], 1) * w.x * .9);
    return c * seen * tp.strength;
}

float4 outline(float2 uv) {
    float2 px = 1 / tp.f->out_res;
    float4 own = T2[tp.mask].SampleLevel(S_LINEAR, uv, 0), near = 0;
    for (uint i = 0; i < 16; i++) {
        float2 o;
        sincos(i * 6.2831853 / 8 + (i < 8 ? 0 : .39), o.x, o.y);
        near = max(near, T2[tp.mask].SampleLevel(S_LINEAR, uv + o * px * tp.width * (i < 8 ? 1 : 1.9), 0));
    }
    float4 e = saturate((near - own) * 1.25);
    float4 c = float4(float3(1, 1, 1), 1) * e.z * .55;
    c = over(c, float4(.71, .61, 1, 1) * e.w);
    c = over(c, float4(.93, .52, .13, 1) * e.x);
    return over(c, float4(1, .76, .36, 1) * e.y);
}

[shader("fragment")]
float4 fs(V v): SV_Target {
    float4 c = tp.strength > 0 ? raster(v.uv) : 0;
    return tp.outline > 0 ? over(c, outline(v.uv)) : c;
}

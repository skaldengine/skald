// Bilder, die in einer 3D-Szene stehen (`sprite` an einem Ding ohne [canvas]). Sie verdecken wie alles andere und
// bekommen Sonne, Lampen, Schatten und Dunst je Bildpunkt.
#include "air_compose.slang"
#include "fog_beyond.slang"
#include "lights.slang"
#include "mask.slang"
#include "rays.slang"

/// Gegenstück: `CardGpu` in crates/skald-render/src/view/cards.rs
struct Card {
    float3 pos;
    float seed;
    /// Halbe Breite und halbe Höhe
    float3 ax;
    float glow_power;
    float3 ay;
    float lit;
    float4 uv, cell, tint;
    uint color, normal, glow, flags;
    uint flash;
    float dissolve, sway, pad;
};
static const uint C_REPEAT = 1, C_ADD = 8, C_CRISP = 16;
struct Push {
    Frame* f;
    Card* c;
    uint depth, fog;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] float3 p: WORLD;
    [[vk::location(2)]] nointerpolation uint id: ID;
};
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    Card c = pc.c[vi / 6];
    float2 q = Q[vi % 6];
    V o;
    o.p = c.pos + c.ax * (q.x * 2 - 1) + c.ay * (1 - q.y * 2);
    if (c.sway != 0) {
        float t = pc.f->time, w = sin(t * 1.7 + c.seed) * .6 + sin(t * 3.1 + c.seed * 2.3) * .3;
        o.p += normalize(c.ax) * c.sway * w * saturate(1 - q.y);
    }
    o.pos = mul(pc.f->vp, float4(o.p, 1));
    o.uv = lerp(c.uv.xy, c.uv.zw, q);
    o.id = vi / 6;
    return o;
}

float4 unpack(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
float4 read(uint tex, Card c, float2 uv) {
    float2 step = max(fwidth(uv), 1e-5);
    float lod = max(log2(max(step.x, step.y)) + pc.f->mip_bias * .5, 0);
    if (c.flags & C_REPEAT) uv = c.cell.xy + frac((uv - c.cell.xy) / (c.cell.zw - c.cell.xy)) * (c.cell.zw - c.cell.xy);
    else uv = clamp(uv, c.cell.xy - 3.5, c.cell.zw + 3.5);
    // Grobe Punkte bleiben Quadrate, nur ihre Kanten sind so breit wie ein Bildpunkt
    if (c.flags & C_CRISP) uv = floor(uv) + saturate((frac(uv) - .5) / min(step, 1) + .5);
    uint w, h;
    T2[NonUniformResourceIndex(tex)].GetDimensions(w, h);
    return T2[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, uv / float2(w, h), lod);
}
float3 facing_of(Card c, float2 uv, float3 view) {
    float3 x = normalize(c.ax), y = normalize(c.ay), z = cross(x, y);
    if (dot(z, view) < 0) z = -z;
    if (c.normal == NONE_TEX) return z;
    float3 n = read(c.normal, c, uv).xyz * 2 - 1;
    return normalize(x * n.x + y * n.y + z * max(n.z, .05));
}
static const uint NONE_TEX = 0xffffffff;

/// Eine Tafel hat keine Rückseite, die im Dunkeln liegt: Licht greift weiter herum als bei einem Körper
float around(float c) { return saturate((c + .4) / 1.4); }
float3 light_on(Frame* f, float3 p, float3 n, float3 view) {
    float3 l = f->ambient * lerp(.45, 1, n.y * .5 + .5);
    float s = around(dot(n, f->sun_dir));
    if (s > 0 && lum(f->sun_color) > 0 && !shadowed(f, p + view * .03, f->sun_dir, .02, 200, 1))
        l += f->sun_color * cloud_shade(f, p) * s / PI;
    Cell cell = cell_at(f, p);
    for (uint k = 0; k < min(cell.n, 12u); k++) {
        Entry e = f->lamps->entries[cell.at + k];
        Light a = f->lights[e.light & 0xffff];
        Ray2Lamp r = to_lamp(a, p, any_centre(a));
        l += r.e * around(dot(n, r.dir)) * e.weight / PI;
    }
    return l;
}
/// Luft und Nebel zwischen Kamera und Bild, wie beim Wasser
float3 haze(Frame* f, float2 uv, float2 px, float3 p, float w, float3 c) {
    float3 d = p - f->cam;
    float dist = length(d);
    d /= dist;
    through_air(f, uv, d, dist, c);
    fog_beyond(f, d, f->fog_far, dist, c);
    float2 j = blue2(f, uint2(px), 6) - .5;
    float4 fg = T3[pc.fog].SampleLevel(
        S_LINEAR, float3(uv + j / float2(160, 90) * .8, pow(saturate(w / f->fog_far), 1 / 2.2) - .5 / 72), 0);
    return c * fg.a + fg.rgb;
}
/// Farbe ohne Deckkraft malgenommen
float4 shade(V v) {
    Frame* f = pc.f;
    Card c = pc.c[v.id];
    float4 a = read(c.color, c, v.uv);
    float3 view = normalize(f->cam - v.p), glow = c.glow == NONE_TEX ? 0 : read(c.glow, c, v.uv).rgb * c.glow_power;
    a.rgb = a.rgb / max(a.a, 1e-3) * c.tint.rgb;
    a.a *= c.tint.a;
    if (a.a < .004) return 0;
    if (c.lit > 0) a.rgb *= lerp(1, light_on(f, v.p, facing_of(c, v.uv, view), view), c.lit);
    float4 flash = unpack(c.flash);
    a.rgb = lerp(a.rgb + glow, pow(flash.rgb, 2.2) * 1.4, flash.a);
    if (c.dissolve > 0) {
        float n = vnoise(float3(v.uv * .22, c.seed)) * .65 + vnoise(float3(v.uv * .7, c.seed)) * .35;
        float d = n - c.dissolve * 1.05;
        if (d < 0) return 0;
        a.rgb += float3(3, 1.1, .3) * saturate(1 - d / .09) * saturate(c.dissolve * 8);
    }
    a.rgb = haze(f, v.pos.xy * f->res_inv, v.pos.xy, v.p, v.pos.w, a.rgb);
    return a;
}

struct Solid {
    float4 color: SV_Target0;
    float4 mask: SV_Target1;
    float4 motion: SV_Target2;
};
[shader("fragment")]
Solid fs(V v) {
    Frame* f = pc.f;
    float4 c = shade(v);
    float tint = pc.c[v.id].tint.a;
    // Der Rand ist scharf, Durchscheinendes wird gestreut: Beides glättet das Hochskalieren
    float at = tint < .99 ? .5 * tint : .5;
    if (c.a < at || tint < .99 && blue2(f, uint2(v.pos.xy), 3).x > tint) discard;
    float4 q = mul(f->vp_prev, float4(v.p, 1));
    float2 ndc = v.pos.xy * f->res_inv * 2 - 1;
    Solid o;
    o.color = float4(c.rgb, 1);
    o.mask = float4(.35, 0, 0, 0);
    o.motion = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
    return o;
}
/// `blend = "add"`: Licht, das nichts verdeckt
[shader("fragment")]
Over add_fs(V v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    if (z > v.pos.z) discard;
    float4 c = shade(v);
    if (c.a < .004) discard;
    return over(pc.f, float4(c.rgb * c.a, 0));
}

// Bilder, die in einer 3D-Szene stehen (`sprite` an einem Ding ohne [canvas]). Sie verdecken wie alles andere und
// bekommen Sonne, Lampen, Schatten und Dunst je Bildpunkt.
#include "air_compose.slang"
#include "ambient.slang"
#include "fog_beyond.slang"
#include "lights.slang"
#include "mask.slang"
#include "rays.slang"
#include "sky.slang"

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
    /// `flags`: ab Bit 8 die Lichtkanäle
    uint color, normal, glow, flags;
    uint flash;
    float dissolve, sway;
    /// Von hier dorthin, wo es im letzten Bild stand
    float3 back;
};
static const uint C_REPEAT = 1, C_CRISP = 16, C_STILL = 32;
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
    [[vk::location(3)]] float3 was: WAS; // Ort im letzten Bild
};
/// So weit neigt der Wind den oberen Rand, in Metern. t: Sekunden
float lean(Card c, float t) {
    return c.sway * (sin(t * 1.7 + c.seed) * .6 + sin(t * 3.1 + c.seed * 2.3) * .3);
}
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = { float2(0, 0), float2(1, 0), float2(1, 1), float2(0, 0), float2(1, 1), float2(0, 1) };
    Card c = pc.c[vi / 6];
    float2 q = Q[vi % 6];
    V o;
    o.p = c.pos + c.ax * (q.x * 2 - 1) + c.ay * (1 - q.y * 2);
    o.was = o.p + c.back;
    if (c.sway != 0) {
        float3 x = normalize(c.ax) * saturate(1 - q.y);
        o.p += x * lean(c, pc.f->time);
        o.was += x * lean(c, pc.f->time - pc.f->dt);
    }
    o.pos = mul(pc.f->vp, float4(o.p, 1));
    o.uv = lerp(c.uv.xy, c.uv.zw, q);
    o.id = vi / 6;
    return o;
}

float4 unpack(uint c) { return float4(c & 255, c >> 8 & 255, c >> 16 & 255, c >> 24) / 255.0; }
/// wide: so viele Punkte des Bildes deckt ein Bildpunkt
float4 read(uint tex, Card c, float2 uv, float2 wide) {
    float lod = max(log2(max(wide.x, wide.y)) + pc.f->mip_bias * .5, 0);
    if ((c.flags & C_REPEAT) != 0)
        uv = c.cell.xy + frac((uv - c.cell.xy) / (c.cell.zw - c.cell.xy)) * (c.cell.zw - c.cell.xy);
    else
        uv = clamp(uv, c.cell.xy - 3.5, c.cell.zw + 3.5);
    if ((c.flags & C_CRISP) != 0) {
        // Grobe Punkte bleiben Quadrate, nur ihre Kanten sind so breit wie ein Bildpunkt
        float2 edge = floor(uv + .5);
        uv = edge + clamp((uv - edge) / min(wide, 1), -.5, .5);
    }
    uint w, h;
    T2[NonUniformResourceIndex(tex)].GetDimensions(w, h);
    return T2[NonUniformResourceIndex(tex)].SampleLevel(S_LINEAR, uv / float2(w, h), lod);
}
float3 facing_of(Card c, float2 uv, float2 wide, float3 view) {
    float3 x = normalize(c.ax), y = normalize(c.ay), z = cross(x, y);
    if (dot(z, view) < 0) z = -z;
    if (c.normal == NONE) return z;
    float3 n = read(c.normal, c, uv, wide).xyz * 2 - 1;
    return normalize(x * n.x + y * n.y + z * max(n.z, .05));
}

/// Eine Tafel hat keine Rückseite, die im Dunkeln liegt: Licht greift weiter herum als bei einem Körper
float around(float c) { return saturate((c + .4) / 1.4); }
/// Leuchtdichte einer weißen Fläche. Nur die stärkste Lampe wirft Schatten, mehr als zwei Strahlen lohnen sich nicht
float3 light_on(Frame* f, float2 px, float3 p, float3 n, float3 view, uint channels) {
    float3 l = ambient_at(f, p, n), o = p + view * .03;
    float s = around(dot(n, f->sun_dir));
    if (s > 0 && lum(f->sun_color) > 0 && !shadowed(f, o, f->sun_dir, .02, 200, 1))
        l += f->sun_color * cloud_shade(f, p) * s / PI;
    Draw lot = Draw(cell_at(f, p), 8, blue2(f, uint2(px), 4).x);
    float3 sum = 0, top = 0, way = 0;
    float best = 0, reach = 0, w;
    uint id;
    while (lot.next(f->lamps, id, w)) {
        Light a = f->lights[id];
        if ((a.flags & channels) == 0) continue;
        Ray2Lamp r = to_lamp(a, p, any_centre(a));
        float3 e = r.e * around(dot(n, r.dir)) * w / PI;
        float g = lum(e);
        if (g <= 0) continue;
        sum += e;
        if (g > best) {
            best = g;
            top = e;
            way = r.dir;
            reach = (a.flags & LF_BARE) != 0 ? 0 : r.free;
        }
    }
    if (best > lum(sum) * .25 && reach > .1 && shadowed(f, o, way, .02, reach - .05, 1)) sum -= top;
    return l + max(sum, 0);
}
/// Luft und Nebel zwischen Kamera und Bild, wie bei allem anderen in composite.slang
float3 haze(Frame* f, float2 px, float3 p, float w, float3 c) {
    float3 d = p - f->cam;
    float dist = length(d);
    d /= dist;
    float2 uv = px * f->res_inv;
    through_air(f, uv, d, dist, c);
    fog_beyond(f, d, f->fog_far, dist, c);
    float4 fg = fog_within(f, pc.fog, uv, uint2(px), w);
    c = c * fg.a + fg.rgb;
    if ((f->air->on & AIR_SKY) != 0) return c;
    float far = max(min(dist, 900) - f->fog_far, 0);
    if (far <= 0) return c;
    float3 sky = sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8;
    return lerp(c, sky, 1 - exp(-far * f->fog_density * .30));
}
/// Farbe ohne Deckkraft malgenommen
float4 look(V v) {
    Frame* f = pc.f;
    Card c = pc.c[v.id];
    // Vor allen Abzweigungen, danach gibt es keine Ableitungen mehr
    float2 wide = max(fwidth(v.uv), 1e-5);
    float4 a = read(c.color, c, v.uv, wide);
    a.rgb = a.rgb / max(a.a, 1e-3) * c.tint.rgb;
    a.a *= c.tint.a;
    if (a.a < .004) return 0;
    float3 view = normalize(f->cam - v.p);
    if (c.lit > 0) {
        float3 n = facing_of(c, v.uv, wide, view);
        a.rgb *= lerp(float3(1), light_on(f, v.pos.xy, v.p, n, view, c.flags >> 8), c.lit);
    }
    if (c.glow != NONE) a.rgb += read(c.glow, c, v.uv, wide).rgb * c.glow_power;
    float4 flash = unpack(c.flash);
    a.rgb = lerp(a.rgb, pow(flash.rgb, 2.2) * 1.4, flash.a);
    if (c.dissolve > 0) {
        float n = vnoise(float3(v.uv * .22, c.seed)) * .65 + vnoise(float3(v.uv * .7, c.seed)) * .35;
        float d = n - c.dissolve * 1.05;
        if (d < 0) return 0;
        a.rgb += float3(3, 1.1, .3) * saturate(1 - d / .09) * saturate(c.dissolve * 8);
    }
    a.rgb = haze(f, v.pos.xy, v.p, f->near / v.pos.z, a.rgb);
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
    Card c = pc.c[v.id];
    float4 a = look(v);
    float tint = c.tint.a;
    // Der Rand ist scharf, Durchscheinendes wird gestreut: Beides glättet das Hochskalieren
    if (a.a < .5 * tint || a.a <= 0 || tint < .99 && blue2(f, uint2(v.pos.xy), 3).x > tint) discard;
    float4 q = mul(f->vp_prev, float4(v.was, 1));
    float2 ndc = v.pos.xy * f->res_inv * 2 - 1;
    Solid o;
    o.color = float4(a.rgb, 1);
    // Wechselt das Bild der Bewegung, passt das alte nicht mehr. Was immer gleich aussieht, darf ruhig stehen
    o.mask = float4((c.flags & C_STILL) != 0 ? 0 : .35, 0, 0, 0);
    o.motion = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
    return o;
}
/// `blend = "add"`: Licht, das nichts verdeckt
[shader("fragment")]
Over add_fs(V v) {
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float4 a = look(v);
    if (z > v.pos.z || a.a < .004) discard;
    return over(pc.f, float4(a.rgb * a.a, 0));
}

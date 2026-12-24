// Teilchen aus dem Speicher eines Rechenschritts zeichnen: Die Karte bewegt sie selbst, hier werden sie Vierecke. Nur
// in den Fassungen mit OWN, mit OWN_SPECK_LOOK auch die Funktion `particle` des Spiels.
#pragma once
#include "mask.slang"
#include "math.slang"
#include "own_more.slang"
#include "own_speck.slang"
#include "pane_side.slang"

/// Gegenstück: `Push` in crates/skald-render/src/frame/compute/specks.rs
struct Push {
    Frame* f;
    float4 grid; // erste Zelle, Größe, negatives z: hinter dem Rand geht es weiter
    uint row;
    uint count;
    uint depth;
    uint pane; // siehe pane_side.slang
};
[[vk::push_constant]] Push pc;

struct Shown {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV; // in halben Breiten, y nach hinten
    [[vk::location(1)]] float w: W;
    [[vk::location(2)]] float3 at: PLACE;
    [[vk::location(3)]] nointerpolation float4 color: COLOR;
    [[vk::location(4)]] nointerpolation float4 k: KIND; // Weichheit, Zufall, halbe Länge und halbe Breite
    [[vk::location(5)]] nointerpolation float4 fog: FOG;
};
static const float2 CORNERS[6] = {
    float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1)
};

Shown speck_corner(uint n) {
    Frame* f = pc.f;
    float4 h = f->own[pc.row];
    own::Speck s;
    s.id = int(n / 6);
    s.count = int(pc.count);
    s.time = f->time;
    s.eye = f->cam;
    s.random = hash1(float(s.id) * .7549);
    s.pos = s.trail = 0;
    s.size = .02;
    s.color = float4(1, 1, 1, 0);
    s.soft = 1;
    s.was.data = f->grids + uint(pc.grid.x);
    s.was.size = int3(int(pc.grid.y), int(pc.grid.z), int(abs(pc.grid.w)));
    s.was.wrap = pc.grid.w < 0;
    own_speck_of(f, uint(h.x), uint(h.y), s);
    // Alle Ecken an derselben Stelle: Davon zeichnet die Karte nichts
    Shown o = {};
    o.pos = float4(0, 0, 0, 1);
    if (!all(isfinite(s.pos)) || !all(isfinite(s.trail)) || !(s.size > 0) || h.x == 0) return o;
    float3 middle = s.pos - s.trail * .5, v = f->cam - middle;
    float d = length(v), size = min(s.size, 1e3);
    if (d < 1e-3) return o;
    v /= d;
    // Kleiner als ein Bildpunkt wird es blasser statt kleiner, sonst flimmert es
    float px = size / (pixel_size(f) * d), faint = min(px, 1);
    size /= max(faint, 1e-3);
    float3 x = float3(f->view[0].xyz), y = float3(f->view[1].xyz);
    float way = length(s.trail), half_way = 0;
    if (way > size * .01) {
        float3 dir = s.trail / way, side = cross(dir, v);
        if (dot(side, side) > 1e-6) {
            x = normalize(side);
            y = -dir;
            half_way = way * .5;
        }
    }
    float2 q = CORNERS[n % 6];
    q.y *= 1 + half_way / size;
    o.at = middle + (x * q.x + y * q.y) * size;
    o.pos = mul(f->vp, float4(o.at, 1));
    o.uv = q;
    o.w = o.pos.w;
    o.color = own_clean(s.color) * faint * faint;
    o.k = float4(saturate(s.soft), s.random, half_way / size, size);
    float4 c = mul(f->vp, float4(middle, 1));
    float far = pow(saturate(c.w / f->fog_far), 1 / 2.2);
    o.fog = c.w > 0 ? T3[f->fog_tex].SampleLevel(S_LINEAR, float3(c.xy / c.w * .5 + .5, far), 0) : float4(0, 0, 0, 1);
    return o;
}
/// Rund, mit einem Schweif zwei Halbkreise und ein Streifen dazwischen
float shape(Shown v) {
    float r = length(float2(v.uv.x, max(abs(v.uv.y) - v.k.z, 0))), e = fwidth(r);
    float glow = sq(saturate(1 - r * r));
    float a = lerp(1 - smoothstep(1 - e, 1, r), glow, v.k.x);
    // uv.y wächst nach hinten, dort läuft der Schweif aus
    return v.k.z > 0 ? a * lerp(1, .5 - v.uv.y / (v.k.z + 1) * .5, v.k.x) : a;
}
Over speck_pixel(Shown v) {
    Frame* f = pc.f;
    float a = shape(v);
    float4 c = v.color * a;
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float room = (z <= 0 ? 1e4 : f->near / z) - v.w;
#ifdef OWN_SPECK_LOOK
    float4 h = f->own[pc.row];
    if (h.w != 0) {
        own::Particle p;
        p.uv = float2(v.uv.x, -v.uv.y / (1 + v.k.z));
        p.age = 0;
        p.random = v.k.y;
        p.color = v.color;
        p.light = 1;
        p.size = v.k.w;
        p.world = v.at;
        p.distance = length(f->cam - v.at);
        p.view = (f->cam - v.at) / max(p.distance, 1e-4);
        p.time = f->time;
        p.room = room;
        p.soft = saturate(room / max(v.k.w, .001));
        p.pixel = max(fwidth(v.uv.x), fwidth(v.uv.y));
        c = own_clean(own_particle_of(f, uint(h.x), uint(h.y), p));
    }
#endif
    if (room < 0 || other_side(pc.pane, v.pos.xy, v.w) || max(max(c.r, c.g), max(c.b, c.a)) < 1e-4) discard;
    return over(f, float4(c.rgb * v.fog.a + v.fog.rgb * c.a, c.a));
}

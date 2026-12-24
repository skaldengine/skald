// Teilchen einer 2D-Szene: Wo eines gerade ist, folgt aus seinem Stoß, seiner Nummer und der Zeit. So braucht es keinen
// Speicher, den jemand fortschreibt, und auf der CPU keine Arbeit je Teilchen.
// Gegenstück: crates/skald-render/src/view/flat_spark.rs
#include "flat_lit.slang"

struct Kind {
    uint2 color[16]; // Farbe und Deckkraft über das Leben, je zwei halbe Zahlen in einer
    uint size[8];
    uint2 palette[6];
    uint palette_n, look, hit, hot;
    float gravity, drag, swirl, swirl_speed;
    float stretch, spin, bounce;
};
struct Burst {
    float4 rot;
    float4 tint;
    float3 pos;
    uint first; // Nummer seines ersten Teilchens in diesem Bild
    float3 step;
    uint kind;
    float3 area;
    uint shape; // 0 Kasten, 1 Kugel, 2 Ring
    float3 vel;
    float spread;
    float2 life, size;
    float age, span, outward;
    uint seed;
    float low; // Höhe des Bodens darunter
};
struct Push {
    Flat* f;
    Kind* kinds;
    Burst* bursts;
    Layer* layer;
    uint count; // Zahl der Stöße
};
[[vk::push_constant]] Push pc;

static const uint L_CHUNK = 2, L_LEAF = 6, L_STAR = 9, L_SHARD = 10, L_PAPER = 11, L_BUBBLE = 12;
static const uint L_RING = 13, L_SHELL = 14, L_COIN = 15;
static const uint HIT_SLIDE = 1, HIT_BOUNCE = 2, HIT_LAND = 3, HIT_DIE = 4;

/// Halbe Zahl aus den unteren 16 Bit. `f16tof32` verlangt eine Karte, die mit halben Zahlen rechnet, und 2D läuft auch
/// auf älteren. Der Faktor 2^112 gleicht aus, dass die Hochzahlen der beiden Formate verschieden zählen
float half_of(uint h) { return asfloat((h & 0x7fff) << 13 | (h & 0x8000) << 16) * 5.192296858534828e33; }
float4 half4_of(uint2 p) { return float4(half_of(p.x), half_of(p.x >> 16), half_of(p.y), half_of(p.y >> 16)); }
float size_at(Kind* k, uint i) { return half_of(k->size[i >> 1] >> ((i & 1) * 16)); }

float roll(inout uint s) {
    s = s * 747796405u + 2891336453u;
    uint w = ((s >> ((s >> 28) + 4)) ^ s) * 277803737u;
    return float((w >> 22) ^ w) / 4294967296.0;
}
float between(inout uint s, float a, float b) { return a + (b - a) * roll(s); }
float3 cube(inout uint s) {
    float x = between(s, -1, 1), y = between(s, -1, 1), z = between(s, -1, 1);
    return float3(x, y, z);
}
float3 ball(inout uint s) {
    float3 v = cube(s);
    float l = length(v);
    return l > 1e-6 ? v / l * min(l, 1) : 0;
}
float3 turned(float4 q, float3 v) { return v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }

struct Flown {
    float3 by;
    float3 vel;
};
/// Weg nach `t` Sekunden mit Schwere und Luftwiderstand, und wie schnell es dann ist
Flown flown(Kind* k, float3 v, float t) {
    float3 g = float3(0, -k->gravity, 0);
    Flown o;
    if (k->drag < 1e-3) {
        o.by = v * t + g * t * t * .5;
        o.vel = v + g * t;
        return o;
    }
    float3 end = g / k->drag;
    float e = exp(-k->drag * t);
    o.by = end * t + (v - end) * (1 - e) / k->drag;
    o.vel = end + (v - end) * e;
    return o;
}
/// Bis zum Zeitpunkt `t` fliegen. Auf dem Boden prallt es ab, gleitet, bleibt liegen oder vergeht: dann `false`
bool fly(Kind* k, float low, inout float3 p, inout float3 v, float t) {
    for (int n = 0; n < 4; n++) {
        Flown a = flown(k, v, t);
        if (k->hit == 0 || p.y + a.by.y >= low) {
            p += a.by;
            v = a.vel;
            return true;
        }
        if (k->hit == HIT_DIE) return false;
        // Wann trifft es auf? Vorher war es darüber, jetzt ist es darunter
        float from = 0, to = t;
        for (int i = 0; i < 12; i++) {
            float mid = (from + to) * .5;
            if (p.y + flown(k, v, mid).by.y >= low) from = mid;
            else to = mid;
        }
        a = flown(k, v, from);
        p = float3(p.x + a.by.x, low, p.z);
        v = a.vel;
        t -= from;
        if (k->hit == HIT_LAND) {
            v = 0;
            return true;
        }
        v = float3(v.x * .75, k->hit == HIT_BOUNCE ? -v.y * k->bounce : 0, 0);
        if (v.y < .4) {
            // Rollt aus
            float e = exp(-5 * t);
            p.x += v.x * (1 - e) / 5;
            v = float3(v.x * e, 0, 0);
            return true;
        }
    }
    p.y = low;
    v = 0;
    return true;
}

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 q: Q;
    [[vk::location(1)]] nointerpolation float4 color: C;
    [[vk::location(2)]] nointerpolation uint look: L;
    [[vk::location(3)]] nointerpolation uint hot: H;
};
[shader("vertex")]
V vs(uint vi: SV_VertexID) {
    static const float2 Q[6] = {
        float2(-1, 1), float2(1, 1), float2(1, -1), float2(-1, 1), float2(1, -1), float2(-1, -1),
    };
    V o;
    o.pos = float4(2, 2, 0, 1);
    o.q = Q[vi % 6];
    o.color = 0;
    o.look = 0;
    o.hot = 0;
    uint id = vi / 6, a = 0, z = pc.count;
    while (z - a > 1) {
        uint m = (a + z) / 2;
        if (pc.bursts[m].first <= id) a = m;
        else z = m;
    }
    Burst* b = pc.bursts + a;
    Kind* k = pc.kinds + b->kind;
    uint s = b->seed ^ ((id - b->first) * 0x9E3779B1u);
    // Immer in derselben Folge würfeln, sonst springt es von Bild zu Bild
    float back = roll(s);
    float3 place;
    if (b->shape == 0) place = cube(s);
    else if (b->shape != 2) place = ball(s); // Auf Dingen entsteht in 2D nichts
    else {
        float w = roll(s) * 2 * PI;
        place = float3(cos(w), sin(w), 0);
    }
    float3 luck = place;
    place *= b->area;
    float3 v = b->vel * between(s, .72, 1.22);
    v += ball(s) * b->spread;
    // Beginnen alle an einem Punkt, zeigt ihr Zufall, wo außen ist
    float3 away = length(place) > 1e-6 ? place : luck;
    v += away / max(length(away), 1e-6) * b->outward * between(s, .5, 1.2);
    float life = between(s, b->life.x, b->life.y), big = roll(s), turn = roll(s) * 2 * PI, pick = roll(s);
    float t = b->age + back * b->span;
    if (t >= life) return o;
    float3 p = b->pos + turned(b->rot, place) - b->step * back;
    v = turned(b->rot, v);
    if (!fly(k, min(b->low, p.y), p, v, t)) return o;
    // Wirbel nur angedeutet: Jedes schwankt für sich
    float w = turn + t * (1 + k->swirl_speed);
    p.xy += float2(cos(w), sin(w)) * k->swirl * .25 * min(t, 1);

    float x = saturate(t / life) * 15;
    uint i = min(uint(x), 14u);
    float4 c = lerp(half4_of(k->color[i]), half4_of(k->color[i + 1]), x - i) * b->tint;
    if (k->palette_n > 0) c.rgb *= half4_of(k->palette[min(uint(pick * k->palette_n), k->palette_n - 1)]).rgb;
    float grow = lerp(size_at(k, i), size_at(k, i + 1), x - i);
    // Kleiner als ein Punkt wird es nicht. Im Pixelstil fiele es sonst zwischen die Mitten der Punkte: Gezeichnet sind
    // dort drei Viertel des Radius
    float r = max(lerp(b->size.x, b->size.y, big * big) * grow, (pc.f->pixel ? .95 : .5) / pc.f->texels);
    float2 ax = float2(r, 0);
    float speed = length(v.xy), tall = r;
    if (k->stretch > 0 && speed > 1e-3) {
        ax = v.xy / speed * max(r, speed * k->stretch * .5);
    } else if (k->spin != 0 || k->look == L_LEAF || k->look == L_PAPER || k->look == L_CHUNK || k->look == L_SHARD
        || k->look == L_COIN) {
        float q = turn + t * k->spin * (turn > PI ? 1 : -1);
        ax = float2(cos(q), sin(q)) * r;
        // Dünnes wendet sich im Fallen
        if (k->look == L_LEAF || k->look == L_PAPER || k->look == L_COIN) tall *= max(abs(cos(turn * 3 + t * 4)), .2);
    }
    float2 ay = float2(-ax.y, ax.x) / max(length(ax), 1e-6) * tall;
    p.xy += ax * o.q.x + ay * o.q.y;
    o.pos = float4((p.xy + pc.f->nudge) / pc.f->half_size * float2(1, -1), 0, 1);
    o.color = c;
    o.look = k->look;
    o.hot = k->hot;
    return o;
}

/// Deckkraft an dieser Stelle, `q` von −1 bis 1
float cover(uint look, float2 q) {
    float2 b = abs(q);
    float r = length(q), a;
    if (look == L_CHUNK || look == L_PAPER) a = saturate((.9 - max(b.x, b.y)) * 6);
    else if (look == L_SHARD) a = saturate((.9 - max(b.x * .9 + q.y * .5 + .3, -q.y)) * 6);
    else if (look == L_LEAF) a = saturate((.6 * (1 - q.x * q.x) - b.y) * 6);
    else if (look == L_STAR) {
        float2 ray = saturate(1 - b.yx * 7) * saturate(1 - b);
        a = saturate(max(ray.x, ray.y) + sq(saturate(1 - r * 2)));
    } else if (look == L_RING) a = saturate(1 - abs(r - .87) * 11);
    else if (look == L_COIN) a = saturate((.95 - r) * 12);
    else if (look == L_BUBBLE || look == L_SHELL) {
        a = smoothstep(.5, .85, r) * saturate((1 - r) * 8) + sq(saturate(1 - length(q - .35) * 5));
    } else {
        a = saturate(1 - r);
        a = a * a * (3 - 2 * a);
        // Die alte Schwelle im Pixelstil gilt für den Abstand, nicht für die weiche Kante
        if (pc.f->pixel) return r < .75 ? 1 : 0;
    }
    return pc.f->pixel ? (a > .35 ? 1 : 0) : saturate(a);
}
[shader("fragment")]
float4 fs(V v): SV_Target {
    float a = cover(v.look, v.q) * v.color.a;
    if (a < .002) discard;
    float4 c = float4(v.color.rgb * a, a);
    if (!v.hot && pc.f->lit) c.rgb *= received(pc.f, v.pos.xy, float3(0, 0, 1));
    Layer l = pc.layer[0];
    c *= float4(l.tint.rgb * l.tint.a, l.tint.a);
    c.rgb = lerp(c.rgb, pc.f->haze * c.a, l.haze);
    // Was selbst leuchtet, verdeckt nichts
    if (v.hot) c.a = 0;
    return c;
}
/// Was leuchtet, beleuchtet auch seine Umgebung
[shader("fragment")]
float4 emit_fs(V v): SV_Target {
    float a = cover(v.look, v.q) * v.color.a;
    if (!v.hot || a < .002) discard;
    return float4(v.color.rgb * a * pc.layer[0].ground, 0);
}

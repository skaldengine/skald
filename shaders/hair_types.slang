// Haare aus Materialien mit `groom`: was alle ihre Schritte teilen. Gegenstück: crates/skald-render/src/frame/hair.
// Jedes Haar hat eine feste Nummer, daraus folgen Wurzel und Gestalt. Gemerkt wird nur, wie weit einige gerade
// ausgelenkt sind, die Führungen. Alle anderen folgen den drei nächsten.
#pragma once
#include "common.slang"
#include "groom_spots.slang"
#include "math.slang"
#include "noise.slang"

/// Werte aus materials.toml, Gegenstück: `GroomDesc` in crates/skald-render/src/res/groom
struct Groom {
    float3 comb;
    float lift;
    float3 root;
    float length;
    float3 tip;
    float vary;
    float width; // schon dicker, wenn es für andere mit steht
    float taper;
    float bend;
    float fall;
    float curl;
    float turns;
    float clump;
    float clump_size;
    float frizz;
    float under;
    float stiff;
    float damp;
    float weight;
    float wind;
    uint mask; // Farbkanal der Ecken ab 1, 0 = keiner
    float4 spots[4]; // Kugeln im Modell, in denen sie wachsen, siehe groom_spots.slang
    float4 soft;
};
/// Wo ein Haar wächst. Entsteht einmal, siehe hair_seed.slang
struct Strand {
    uint tri; // Dreieck im nahen Strahlennetz
    uint bary; // zweites und drittes Gewicht, je 16 Bit
    uint pull; // so weit ist die Mitte seiner Strähne weg, als Richtung
    float far; // und in Metern
    uint guides; // drei Führungen, je 10 Bit
    uint shares; // Gewicht der ersten und zweiten, Länge, Licht an der Wurzel, je 8 Bit
};
static const uint SEGS = 8; // feinste Teilung
static const uint POINTS = SEGS + 1;
/// Ein Punkt einer Führung. Auslenkung aus der Ruhelage, deshalb stört es sie nicht, wenn die Welt umzieht
struct Bend {
    float3 now; // Auslenkung in der Welt
    float3 old; // im letzten Bild
    float3 speed; // m/s
};
/// Ein Punkt eines gezeichneten Haars
struct Bead {
    float3 pos;
    uint was_xy; // Weg zurück zum Ort im letzten Bild, halbe Genauigkeit
    uint was_z; // oben: welche Fläche
    uint strand;
};
/// Eine behaarte Fläche in diesem Bild
struct Hair {
    Vertex* verts;
    uint* idx;
    SkinnedVertex* now;
    float* sums; // Fläche bis einschließlich jedes Dreiecks, nur solange die Haare entstehen
    Strand* strands;
    float4* spots; // Wurzeln der Führungen im Modell
    Bend* bends;
    Bead* beads; // ihr Stück im Speicher aller
    uint* args; // gezeichnete Haare, dann der Befehl zum Zeichnen
    Groom g;
    float4 ball; // daran schmiegt sich langes Haar: Mitte im Modell, Radius
    uint tris; // Dreiecke des Netzes
    uint grown; // Haare insgesamt
    uint guides;
    uint count; // davon in diesem Bild
    uint segs;
    float wider;
    float scale; // Größe der Figur
    uint thing; // Zeile in der Instanztabelle
    uint material;
    uint steps; // Rechenschritte der Bewegung in diesem Bild, 0 = nur weitergeben
    uint fresh; // 1 = alles in Ruhelage
    uint sun; // Kachel im Schattenbild, NONE = keine
    float3 mid; // Kugel um die Figur samt Haaren
    float reach;
    float focal; // Bildpunkte je Meter in einem Meter
    uint room; // so viele werden höchstens gezeichnet, auch wenn mehr zu sehen wären
    uint pad;
};
struct HairPush {
    Frame* f;
    Hair* all;
    uint n; // welche Fläche
    uint first; // Haare binden: ab diesem. Schatten: ab dieser Fläche
    uint count;
    uint hzb;
    uint2 hzb_size;
    uint hzb_mips;
    uint ids; // je Bildpunkt sein Haar
    uint depth;
    uint material;
    uint sun_map; // Schattenbild
    uint sun_light; // wie viel Sonne ankommt
    uint dst[5]; // Farbe, Normale, Material, Bewegung, Leuchten
    uint pad;
};
[[vk::push_constant]] HairPush pc;

/// Wie p + i. Der Treiber von Intel (Arc, 101.9150) stürzt beim Übersetzen ab, wenn ein Shader so in ein Feld von
/// Strukturen mit 24 oder 36 Byte zeigt und danach in mehreren Zweigen dorthin schreibt. Selbst gerechnet geht es
T* nth<T>(T* p, uint i) { return (T*)(uint64_t(p) + uint64_t(i) * sizeof(T)); }

static const uint ACROSS = 256; // Gruppen von Mesh-Shadern nebeneinander
/// Haare je Gruppe, sodass Ecken und Dreiecke hineinpassen
uint per_group(uint segs) { return segs >= SEGS ? 3 : segs >= SEGS / 2 ? 6 : 10; }

float3x3 frame_of(float3 a, float3 b, float3 c) {
    // Fällt ein Dreieck beim Verformen zusammen, bleibt wenigstens eine Zahl übrig
    float3 x = normalize(b - a + float3(1e-9, 0, 0)), z = normalize(cross(b - a, c - a) + float3(0, 1e-14, 0));
    return float3x3(x, cross(z, x), z);
}
/// Drei Ecken: im Modell, jetzt und im letzten Bild
struct Plot {
    uint3 v;
    float3 w; // Gewichte
    float3x3 rest, now, old;
    float3 p, at, was; // Wurzel
};
Plot plot_of(Hair* h, Strand s) {
    Plot o;
    o.v = uint3(h->idx[s.tri * 3], h->idx[s.tri * 3 + 1], h->idx[s.tri * 3 + 2]);
    float2 b = float2(s.bary & 0xffff, s.bary >> 16) / 65535.0;
    o.w = float3(1 - b.x - b.y, b);
    float3 a0 = h->verts[o.v.x].pos, a1 = h->verts[o.v.y].pos, a2 = h->verts[o.v.z].pos;
    float3 b0 = h->now[o.v.x].pos, b1 = h->now[o.v.y].pos, b2 = h->now[o.v.z].pos;
    float3 c0 = h->now[o.v.x].prev, c1 = h->now[o.v.y].prev, c2 = h->now[o.v.z].prev;
    o.rest = frame_of(a0, a1, a2);
    o.now = frame_of(b0, b1, b2);
    o.old = frame_of(c0, c1, c2);
    o.p = a0 * o.w.x + a1 * o.w.y + a2 * o.w.z;
    o.at = b0 * o.w.x + b1 * o.w.y + b2 * o.w.z;
    o.was = c0 * o.w.x + c1 * o.w.y + c2 * o.w.z;
    return o;
}
/// Richtung aus dem Modell in die Welt, wie das Dreieck gerade steht
float3 turned(float3x3 rest, float3x3 now, float3 v) { return mul(mul(rest, v), now); }
/// Glatte Normale der Haut im Modell
float3 rest_normal(Hair* h, Plot t) {
    return normalize(unpack_n(h->verts[t.v.x].normal) * t.w.x + unpack_n(h->verts[t.v.y].normal) * t.w.y
        + unpack_n(h->verts[t.v.z].normal) * t.w.z);
}
/// Und in der Welt
float3 skin_normal(Hair* h, uint3 v, float3 w) {
    return normalize(unpack_n(h->now[v.x].normal) * w.x + unpack_n(h->now[v.y].normal) * w.y
        + unpack_n(h->now[v.z].normal) * w.z);
}
/// Nässe eines Haars, 0 bis 1. y: Höhe in der Welt
float soaked_at(Hair* h, float y) {
    Instance* i = pc.f->instances + h->thing;
    float water = floor(i->wet.x) / 255 * smoothstep(.05, -.05, y - i->wet.y);
    return saturate(max(frac(i->wet.x), water));
}

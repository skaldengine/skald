// Was alle Schritte der Teilchen teilen: Speicherlayouts und Daten vom Programm.
// Gegenstück: crates/skald-render/src/view/effects.rs und frame/effects/mod.rs
#pragma once
#include "common.slang"
#include "flow_grid.slang"

/// Ein lebendes Teilchen
struct Part {
    float3 pos;
    float age;
    float3 vel;
    float life;
    uint kind;
    uint flags;
    float size;
    float turn; // Startwinkel und zugleich fester Zufall, 0 bis 2 π
    uint2 tint; // Farbe und Deckkraft als halbe Zahlen
    uint seen; // je 8 Bit: Sonne, Himmel
    uint lamp_dir;
    uint2 lamp; // Licht der Lampen
    uint plane_n; // Fläche voraus, auf die es trifft. Was in einer Ebene liegt, siehe `lies`, merkt sich hier seine
    float plane_d; // und als Winkel, wohin darin sein Vorn zeigt
};
static const uint P_REST = 1; // liegt
static const uint P_HIT = 2; // hat schon etwas getroffen
static const uint P_LIT = 4; // Licht ist schon einmal gemessen
static const uint P_PLANE = 8;

struct FxKind {
    uint2 color[16];
    uint size[8];
    uint look, flags;
    float gravity, drag;
    float wind, swirl, swirl_scale, swirl_speed;
    float bounce, ground, lit, stretch;
    float spin, soft;
    uint child, childs;
    uint2 palette[6];
    uint palette_n;
    float follow; // Anteil der Bewegung seiner Quelle, den ein Teilchen mitmacht
    float pull, orbit; // Beschleunigung zu einem Punkt der Quelle hin und um ihre y-Achse herum
    float3 pull_at;
    float pull_range; // so weit reicht beides, 0 = überall
    float trail, trail_width; // Sekunden, die eine Spur zurückreicht, und ihre Breite mal der Größe
    uint own; // Zeile eines Shaders des Spiels in Frame::own, 0 = keiner
    float sweep; // so weit reicht der Bogen eines Hiebs, negativ von links nach rechts
};
static const uint L_SMOKE = 0, L_GLOW = 1, L_CHUNK = 2, L_SPARK = 3, L_FLAME = 4, L_DROP = 5, L_LEAF = 6, L_MOTE = 7;
static const uint L_FLASH = 8, L_STAR = 9, L_SHARD = 10, L_PAPER = 11, L_BUBBLE = 12;
static const uint L_RING = 13, L_SHELL = 14, L_COIN = 15, L_ARC = 16, L_RUNE = 17, L_CRACK = 18, L_STAIN = 19;
static const uint L_VORTEX = 20, L_ZAP = 21;
/// Ab hier zeichnet effect_haze.slang: Es verbiegt nur, was dahinter liegt
static const uint L_HAZE = 22, L_SHOCK = 23;
static const uint HIT = 7, HIT_SLIDE = 1, HIT_BOUNCE = 2, HIT_LAND = 3, HIT_DIE = 4;
static const uint FX_SINKS = 8, FX_FLOATS = 16, FX_CHILD_HIT = 32, FX_CHILD_END = 64, FX_WATER = 128;
/// Vergeht in der Mitte, zu der es gezogen wird
static const uint FX_SINK = 256;

struct FxBatch {
    float3 pos;
    uint count;
    float3 step;
    uint kind;
    float3 area;
    uint shape;
    float3 vel;
    float spread;
    float4 rot;
    float4 tint;
    float2 life;
    float2 size;
    float age, span, outward;
    uint seed;
    uint first;
    uint home; // Platz der Quelle in `homes`, 0 = keiner
    uint thing; // auf dem es entsteht: Zeile in `instances` + 1
    uint tris; // Dreiecke einer Figur
};
/// Quelle, nach der sich lebende Teilchen richten: jetzt und im letzten Bild
struct FxHome {
    float3 pos;
    float scale;
    float4 rot;
    float3 last;
    uint pad;
    float4 last_rot;
};
/// Druckwelle, die Luft vor sich herschiebt
struct FxGust {
    float3 pos;
    float radius;
    float power; // m/s
    float front; // so weit ist sie schon gekommen
    float age;
    uint pad;
};
/// Spur hinter einem Teilchen: die letzten Orte im Kreis, in w die Uhrzeit
struct FxTrail {
    uint owner;
    uint head;
    uint2 pad;
    float4 at[16];
};
static const uint TRAILS = 4096, TRAIL = 16;
/// Was außer den Teilchen selbst noch gebraucht wird
struct FxWorld {
    FxBatch* models;
    FxHome* homes;
    FxGust* gusts;
    FxTrail* trails;
    uint* trailing; // Nummern der Teilchen mit Spur
    FlowGrid* flows; // wo Feuer und Rauch in der Nähe strömen
    uint gusts_n;
    uint flows_n;
};
/// Ein Teilchen bringt andere hervor
struct FxEvent {
    float3 pos;
    uint model;
    float3 n;
    uint seed;
};
static const uint EVENTS = 4096;
static const uint BINS = 1024;
/// Zähler und Aufrufe, die die Karte sich selbst schreibt
struct FxCount {
    int free_n;
    uint alive[2];
    uint events;
    uint3 step_args;
    uint shown;
    uint3 child_args;
    uint trail_next;
    uint4 draw;
    uint3 show_args;
    uint pad1;
    uint trail_verts;
    uint3 trail_rest;
    uint bins[BINS];
};

/// lists: freie Plätze, dann lebende (zwei Hälften), dann die sichtbaren von fern nach nah
struct Push {
    Frame* f;
    Part* parts;
    uint* lists;
    FxCount* count;
    FxKind* kinds;
    FxBatch* batches;
    FxWorld* world;
    FxEvent* events;
    uint depth, sheet_a, sheet_b, flow;
    uint n, cap;
    float dt;
    uint at; // welche Hälfte der lebenden Teilchen gilt
    float3 wind;
    uint pane; // vorderste Fläche von Glas << 2, dazu 1: nur dahinter, 2: nur davor
    float3 shift;
    uint batches_n;
};
[[vk::push_constant]] Push pc;

float4 half4_of(uint2 p) { return float4(f16tof32(p.x), f16tof32(p.x >> 16), f16tof32(p.y), f16tof32(p.y >> 16)); }
uint2 to_half4(float4 v) {
    uint4 h = f32tof16(v);
    return uint2(h.x | h.y << 16, h.z | h.w << 16);
}
/// Verlauf der Farbe und der Größe, q: Anteil des Lebens
float4 color_over(FxKind* k, float q) {
    float x = saturate(q) * 15;
    uint i = min(uint(x), 14u);
    return lerp(half4_of(k->color[i]), half4_of(k->color[i + 1]), x - i);
}
float size_at(FxKind* k, uint i) { return f16tof32(k->size[i >> 1] >> ((i & 1) * 16)); }
float size_over(FxKind* k, float q) {
    float x = saturate(q) * 15;
    uint i = min(uint(x), 14u);
    return lerp(size_at(k, i), size_at(k, i + 1), x - i);
}
/// Untere Hälfte von `kind`: die Art, darüber der Platz der Quelle
FxKind* kind_of(Part p) { return pc.kinds + (p.kind & 0xffff); }
uint home_of(Part p) { return p.kind >> 16; }
/// Punkt mit einem Quaternion drehen
float3 turned(float4 q, float3 v) { return v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
/// Liegt in der Ebene seiner Quelle, statt sich zur Kamera zu drehen
bool lies(uint look) { return look == L_RING || (look >= L_ARC && look <= L_VORTEX); }

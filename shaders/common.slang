// Was alle Shader teilen: Bindungen und Speicherlayouts.
// Der Aufbau muss zu crates/skald-render/src/gpu_types.rs passen.
#pragma once
#include "lamp_types.slang"
#include "air_types.slang"
#include "contact_types.slang"
#include "face.slang"

[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(0, 0)]] Texture3D<float4> T3[];
[[vk::binding(0, 0)]] Texture2D<uint> TU[];
[[vk::binding(1, 0)]] RWTexture2D<float4> RW[];
[[vk::binding(1, 0)]] RWTexture3D<float4> RW3[];
[[vk::binding(2, 0)]] SamplerState SMP[];
[[vk::binding(3, 0)]] RaytracingAccelerationStructure TLAS[];

#define S_ANISO SMP[0]
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define S_MIN SMP[3]
#define S_REPEAT SMP[4]

static const uint NONE = 0xffffffff;

/// Kante einer Textur in Punkten. Feine Stufen können fehlen, deshalb steht die Größe nirgends fest
float tex_size(uint id) {
    uint w, h;
    T2[NonUniformResourceIndex(id)].GetDimensions(w, h);
    return float(max(w, h));
}
/// Stufe, in der die Textur etwa so viele Punkte breit ist
float tex_level(uint id, float px) { return max(0, log2(tex_size(id) / px)); }

#include "common_clear.slang"
/// Ob dieser Shader Glas und Aufkleber kennt. Das Licht gibt es in zwei Fassungen, siehe rt_clear.slang
#ifdef NO_CLEAR
static const bool CLEAR = false;
#else
static const bool CLEAR = true;
#endif

struct Vertex {
    float3 pos;
    uint normal;
    uint tangent;
    float2 uv;
    uint color;
};
struct Cluster {
    float4 sphere;
    uint cone;
    uint vert_off;
    uint tri_off;
    uint counts;
    float4 lod_sphere;
    float4 parent_sphere;
    float lod_error;
    float parent_error;
};
/// Zusammenfassung von 64 Clustern, damit weit entfernte Objekte fast nichts kosten.
struct Chunk {
    float4 sphere;
    float min_error;
    float max_parent;
    uint first;
    uint count;
};
struct SkinnedVertex {
    float3 pos;
    uint normal;
    float3 prev;
    uint tangent;
};

struct Mesh {
    Vertex* verts;
    Cluster* clusters;
    uint* cverts;
    uint* ctris;
    uint* rt_idx;
    uint* rt_mat;
    uint* materials;
    Chunk* chunks;
    float4 sphere;
    uint cluster_count;
    uint chunk_count;
    float rt_error;
    uint pad;
};

struct Instance {
    float4 m0, m1, m2; // Objekt → Welt, zeilenweise
    float4 p0, p1, p2; // dasselbe im letzten Frame
    SkinnedVertex* skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow; // automatische Schneeauflage 0..1
    float glow; // Runen, Glut
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    uint* materials; // eigene Farben statt der Tabelle des Netzes, meist die des Netzes
    float4 origin; // Figuren: Standort und Größe
    uint rt_first; // erstes Dreieck des benutzten Raytracing-Netzes
    float lod_error; // Figuren: erlaubter Fehler für alle Cluster gemeinsam, passend zu den verformten Ecken
    float2 wet; // siehe material_wet.slang: ganzer Teil Wasser * 255, Bruchteil Regen; Höhe in der Welt
    Face* face; // Figuren mit Gesicht
    Decal* decals; // haften daran, Orte im Modell. Anzahl ab Bit 16 von flags
    uint channels; // welche Lichtkanäle es beleuchten
    uint pad;
};
static const uint I_TERRAIN = 1;
static const uint I_NO_SHADOW = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8; // hat ausgeschnittenes Material
static const uint I_HOLES = 16; // alles daran kann Löcher bekommen
static const uint I_LAMP = 32; // ist selbst eine Lampe: Sein Leuchten zählt schon als direktes Licht
static const uint I_GLASS = 128; // etwas daran lässt Licht durch, die Arten stehen ab Bit 8
static const uint I_CLEAR = 64; // alles daran

struct Layer {
    uint base, norm, orm;
    float tile;
    float4 tint;
    float rough;
    float metal;
    float bump;
    float pom;
    float hex; // Muster ohne Wiederholung: -1 aus, 0 nur versetzt, 1 auch gedreht
};
struct Material {
    Layer a, b;
    Layer c; // nur Gelände: Fels an Steilhängen, tile 0 = keiner
    float3 emissive;
    uint flags;
    float3 mean; // mittlere Farbe für Raytracing
    float mean_rough;
    float mean_metal;
    float sss;
    float folds; // Knitterfalten im Stoff
    float sparkle;
    float blend_sharp;
    float snow_scale;
    float glow_mask;
    float wear; // Schmutz, Wasserläufe, abgeriebene Kanten
    float moss; // Moos und Flechten
    float contact; // wie sehr der Boden an ihm hochkriecht, siehe material_contact.slang
    float vary; // wie verschieden Dinge aus demselben Material aussehen
    uint stack, stack_n; // weitere Lagen: erste Zeile in der Materialtabelle und wie viele
    Glass glass;
};
static const uint M_UV_A = 1;
static const uint M_UV_B = 2;
static const uint M_LAYER_B = 4;
static const uint M_TWO_SIDED = 8;
static const uint M_TERRAIN = 16;
static const uint M_RUNES = 32;
static const uint M_GEM = 64;
static const uint M_NO_SNOW = 128;
static const uint M_CLOTH = 256;
static const uint M_EMBER = 512;
static const uint M_GRAIN = 1024;
static const uint M_MOUNTAIN = 2048;
static const uint M_CUT = 4096; // Blatt: Deckkraft statt Höhe im Alphakanal, Licht scheint durch
static const uint M_GLASS = 1u << 14; // lässt Licht durch, siehe Glass
static const uint M_EVERGREEN = 8192; // färbt sich im Herbst nicht
static const uint M_FUR = 1u << 19; // Haare: Emission trägt dann die Richtung der Strähne
static const float LEAF = .45; // Kennung im vierten Materialkanal

/// Feuer als Volumen: Farbe wird mit der Flammenfarbe gemischt, heat = 0 ist aus
struct Fire {
    float3 pos;
    float scale;
    float3 tint;
    float heat;
};
/// Was Pflanzen beiseite drückt (gust = 0) oder mit seinem Luftzug zaust (gust > 0)
struct Tread {
    float3 pos;
    float radius;
    float3 vel;
    float gust;
};
/// Dunst: Ellipsoid, das den Volumennebel verdichtet. rise = Auftrieb der Schwaden
struct Mist {
    float3 pos;
    float density;
    float3 x; // Achsen, durch die halbe Ausdehnung geteilt
    float rise;
    float3 y;
    uint kind;
    float3 z;
    float soft;
    float3 color;
    float clumps; // 0 = gleichmäßig, 1 = Schwaden
    float dust;
    uint3 pad;
};

/// Wasserfall: Mitte der Kante, Mitte des Aufschlags, Fallrichtung in der Ebene
struct Fall {
    float3 top;
    float width;
    float3 base;
    float speed;
    float2 dir;
    float2 pad;
};

struct Frame {
    Instance* instances;
    Mesh* meshes;
    Material* materials;
    Light* lights;
    float4x4 vp; // mit Jitter
    float4x4 vp_clean;
    float4x4 vp_prev;
    float4x4 inv_vp; // mit Jitter
    float4x4 inv_vp_prev;
    float4x4 view;
    float4 frustum[5];
    float3 cam;
    float time;
    float3 cam_prev;
    uint number;
    float2 res;
    float2 res_inv;
    float2 out_res;
    float2 jitter;
    float3 sun_dir;
    float sun_radius;
    float3 sun_color;
    float exposure;
    float3 fog_color;
    float fog_density;
    float3 sky_zenith;
    float sky_intensity;
    float3 sky_horizon;
    float aurora;
    Fire* fires;
    uint fires_n;
    float see_through;
    float2 trail_center;
    float trail_size;
    float trail_depth;
    float near;
    float lod_px;
    float wind;
    float mip_bias;
    uint light_count;
    uint instance_count;
    uint blue_noise;
    uint trail_tex;
    uint snow_base;
    uint snow_norm;
    uint snow_orm;
    uint sky_tex;
    uint fog_tex;
    uint fire_first;
    uint fire_count;
    uint reset;
    float fog_height;
    float cloud;
    float dt;
    uint debug;
    float3 grade_lift;
    float saturation;
    float focus;
    float aperture;
    float vignette;
    float fade;
    float3 ambient;
    float snowfall;
    uint packed_base;
    uint packed_norm;
    uint packed_orm;
    uint moon;
    float contrast;
    uint sky_img;
    float sky_turn;
    uint water_map;
    float4 water_area; // Ecke x, z, 1/Kante, Schwappen der Uferlinie
    Mist* mists;
    uint mists_n;
    float fog_far;
    uint moss_base;
    uint moss_norm;
    uint moss_orm;
    uint falls_n;
    Fall* falls;
    Tread* treads;
    uint treads_n;
    float squeeze; // Stauchung der Linse, 1 = keine
    float3 origin; // Muster und Rauschen hängen an Ort - origin: So läuft nach einem Szenenwechsel alles weiter
    uint damp_map; // Nässe, die bewegtes Wasser zurücklässt, siehe water_live.slang
    float4 damp_area; // Ecke x, z, 1/Kante, Nullpunkt der Höhen
    uint glass_n; // durchsichtige Dinge in clear_world, 0 = keine
    uint glass_tint; // Farbe der Sonne hinter Glas, oder NONE
    uint glass_depth; // Abstand der vordersten Glasfläche, oder NONE
    uint decals_n;
    Decal* decals;
    uint glass_mask; // wie viel ein Bildpunkt vom Glas statt vom Dahinter zeigt, gilt mit glass_depth
    uint pad_g;
    Lamps* lamps; // siehe lamp_types.slang
    uint2 pad_l;
    uint64_t clear_world, decal_world; // Welten für Strahlen: nur Durchsichtiges, nur Aufkleber
    // Was der Spieler sich leistet, siehe crates/skald-render/src/quality
    uint4 rays; // ein Strahl je so viele Punkte für Sonne, Indirektes, Spiegelungen (0 = keiner); Proben je Strahl
    float4 reach; // wie weit Indirektes und Spiegelungen reichen (m), bis zu welcher Rauheit gespiegelt wird
    uint hit_shadows; // Schatten der Lampen auch an Treffern
    uint bounces;
    uint water; // 1 niedrig … 4 sehr hoch
    uint reference; // 1 = messen: kein Korn, feste Belichtung. 2 = Vergleichsbild ansammeln
    Air* air; // Himmel, Wolken, Wetter
    Contact* contact; // Boden an Dingen, 0 = aus
};

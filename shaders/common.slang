// Was alle Shader teilen: Bindungen und Speicherlayouts.
// Der Aufbau muss zu crates/skald-render/src/gpu_types.rs passen.
#pragma once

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

struct Vertex {
    float3 pos;
    uint normal;
    uint tangent;
    float2 uv;
    uint color;
};
/// Cluster in einem Block, siehe cluster.slang
struct Cluster {
    float4 sphere;
    float4 lod_sphere;
    float4 uv; // Anfang und Schrittweite
    uint cone;
    uint vert_off;
    uint tri_off;
    uint counts; // Bits 0–7 Ecken, 8–15 Dreiecke, 16–31 Material
    float lod_error;
    float parent_error;
    uint child; // Seite mit der feineren Fassung, FINEST oder HERE
    uint pad;
};
static const uint FINEST = 0xffffffff;
static const uint HERE = 0xfffffffe;
/// Knoten im Baum eines Netzes. Mit GROUP in `count` eine Gruppe, ihre Kinder sind dann Cluster
struct Node {
    float4 sphere;
    float4 lod_sphere;
    float error;
    uint first;
    uint count;
    uint page; // HERE = liegt immer auf der Karte
};
static const uint GROUP = 0x80000000;
/// Ecke eines Clusters: Ort auf dem Raster des Netzes, Normale und Tangente zusammen in 32 Bit
struct Corner {
    uint2 pos;
    uint frame;
    uint uv;
    uint color;
};
/// Speicher der Seiten. `table` nennt zu jeder Seite ihren Platz, NONE = nicht da
struct Pages {
    uint* table;
    uint* feed; // wie dringend jede Seite in diesem Bild gebraucht wird, 0 = nicht
    uint* asked; // welche das sind
    uint* chunks[64];
};
/// Teil eines Strahlennetzes. Dahinter stehen seine Ecken, dann seine Dreiecke
struct RayPart {
    float4 uv;
    uint verts;
    uint tris;
    uint2 pad;
};
struct RayTri {
    uint16_t v[3];
    uint16_t material;
};
struct SkinnedVertex {
    float3 pos;
    uint normal;
    float3 prev;
    uint tangent;
};

struct Mesh {
    Cluster* clusters; // Block, der immer da ist. Seine Verweise zählen ab `data`
    uint* data;
    Node* nodes;
    uint* materials;
    Vertex* verts; // ab hier nur Figuren: gemeinsame Ecken und Listen darüber
    uint* cverts;
    uint* ctris;
    uint* rt_idx;
    uint* rt_mat;
    float4 sphere;
    int3 grid_min;
    float grid;
    uint page_first; // erste Seite in `Pages::table`
    uint page_count;
    uint node_count;
    float rt_error;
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
    uint rt_first; // Figuren: erstes Dreieck des benutzten Raytracing-Netzes
    float lod_error; // Figuren: erlaubter Fehler für alle Cluster gemeinsam, passend zu den verformten Ecken
    RayPart* rays; // alles andere: Teil des Strahlennetzes, zu dem dieser Eintrag gehört
};
static const uint I_TERRAIN = 1;
static const uint I_NO_SHADOW = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8; // hat ausgeschnittenes Material
static const uint I_HOLES = 16; // alles daran kann Löcher bekommen
static const uint I_UNSEEN = 32; // nur für Strahlen da

struct Layer {
    uint base, norm, orm;
    float tile;
    float4 tint;
    float rough;
    float metal;
    float bump;
    float pom;
    float relief; // so weit steht die Fläche heraus, in Metern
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
    float relief; // höchste Stelle aller Lagen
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
static const float LEAF = .45; // Kennung im vierten Materialkanal

struct Light {
    float3 pos;
    float radius;
    float3 color;
    float range;
    float3 dir;
    float cone;
};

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
    float3 size;
    float rise;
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
    uint pad_t;
    float3 origin; // Muster und Rauschen hängen an Ort - origin: So läuft nach einem Szenenwechsel alles weiter
    uint pad_o;
    Pages* pages;
};

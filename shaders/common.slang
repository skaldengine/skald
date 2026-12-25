#pragma once
#include "lamp_types.slang"
#include "air_types.slang"
#include "contact_types.slang"
#include "plan_types.slang"
#include "face.slang"
#include "rubber_types.slang"
#include "indirect_types.slang"
#include "material_types.slang"
#include "mesh_types.slang"

[[vk::binding(0, 0)]] Texture2D<float4> T2[];
[[vk::binding(0, 0)]] Texture3D<float4> T3[];
[[vk::binding(0, 0)]] Texture2D<uint> TU[];
[[vk::binding(1, 0)]] WTexture2D<float4> RW[];
[[vk::binding(1, 0)]] WTexture3D<float4> RW3[];
[[vk::binding(2, 0)]] SamplerState SMP[];
[[vk::binding(3, 0)]] RaytracingAccelerationStructure TLAS[];

#define S_ANISO SMP[0]
#define S_LINEAR SMP[1]
#define S_POINT SMP[2]
#define S_MIN SMP[3]
#define S_REPEAT SMP[4]

static const uint NONE = 0xffffffff;

float tex_size(uint id) {
    uint w, h;
    T2[NonUniformResourceIndex(id)].GetDimensions(w, h);
    return float(max(w, h));
}
float tex_level(uint id, float px) { return max(0, log2(tex_size(id) / px)); }
#include "common_clear.slang"
#include "image_access.slang"

struct Instance {
    float4 m0, m1, m2;
    float4 p0, p1, p2;
    SkinnedVertex* skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow;
    float glow;
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    uint* materials;
    float4 origin;
    uint rt_first;
    float lod_error;
    float2 wet;
    Face* face;
    Decal* decals;
    uint* rays;
    uint channels;
    uint scars;
    uint dirt;
    float lift;
    uint own;
    float reach;
};
static const uint I_TERRAIN = 1;
static const uint I_NO_SHADOW = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8;
static const uint I_HOLES = 16;
static const uint I_LAND = 1u << 24;
static const uint I_LAMP = 32;
static const uint I_UNSEEN = 1u << 25;
static const uint I_OWN = 1u << 27;
static const uint I_MOVED = 1u << 28;

struct Fire {
    float3 lo;
    float heat;
    float3 size;
    float taper;
    float3 tint;
    float scale;
    uint first;
    uint count;
    uint gas;
    float pace;
    float rise;
    float2 lean;
    float foot;
};
struct Tread {
    float3 pos;
    float radius;
    float3 vel;
    float gust;
};
struct Mist {
    float3 pos;
    float density;
    float3 x;
    float rise;
    float3 y;
    uint kind;
    float3 z;
    float soft;
    float3 color;
    float clumps;
    float dust;
    uint3 pad;
};

struct Fall {
    float3 top;
    float width;
    float3 base;
    float speed;
    float2 dir;
    float2 pad;
};

static const uint T_LEAVES = 1;
static const uint T_FOAM = 4;
static const uint T_SPREAD = 8;
static const uint T_JUMP = 16;
static const uint T_SHINE = 64;
static const uint T_DENOISE_GROUP = 1u << 10;
static const uint T_DENOISE_PAST = 1u << 11;
static const uint T_DENOISE_SUN = 1u << 12;
static const uint T_UPSCALE_GROUP = 1u << 13;
static const uint T_LIGHT_DARK = 1u << 8;
static const uint T_LIGHT_SURE = 1u << 9;
static const uint T_FOG_REST = 1u << 14;
static const uint T_CLOUD_NEAR = 1u << 16;
static const uint T_COMPOSITE_LAMPS = 1u << 19;
static const uint T_WATER_UNSEEN = 1u << 17;
static const uint2 T_TRACKS_MARKS = uint2(0, 1u << 0);
static const uint2 T_MATERIALS_HIDDEN = uint2(0, 1u << 1);
static const uint2 T_MATERIALS_SIDE = uint2(0, 1u << 2);
static const uint2 T_MATERIALS_DRY = uint2(0, 1u << 3);
static const uint2 T_GEOMETRY_LEAF = uint2(0, 1u << 4);
static const uint2 T_MATERIALS_OWN = uint2(0, 1u << 6);
static const uint2 T_GEOMETRY_ORDER = uint2(0, 1u << 5);
static const uint T_GLASS_HALF = 1u << 20;
static const uint T_GLASS_PACK = 1u << 21;
static const uint T_GLASS_GRID = 1u << 22;
static const uint T_GLASS_FIRST = 1u << 23;
static const uint T_GLASS_SCREEN = 1u << 24;
static const uint T_GLASS_ROUGH = 1u << 25;
static const uint T_GLASS_WEIGHT = 1u << 26;
static const uint T_GLASS_DETAIL = 1u << 27;
static const uint T_GLASS_COLOURS = 1u << 28;
static const uint T_GLASS_REST = 1u << 29;
static const uint T_GLASS_MIRROR = 1u << 30;

struct Frame {
    Instance* instances;
    Mesh* meshes;
    Material* materials;
    Light* lights;
    float4x4 vp;
    float4x4 vp_clean;
    float4x4 vp_prev;
    float4x4 inv_vp;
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
    uint trail_at;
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
    float4 water_area;
    Mist* mists;
    uint mists_n;
    float fog_far;
    uint moss_base, moss_norm, moss_orm;
    uint falls_n;
    Fall* falls;
    Tread* treads;
    uint treads_n;
    float squeeze;
    float3 origin;
    uint damp_map;
    float4 damp_area;
    CLEAR_FRAME
    Lamps* lamps;
    Plan* plan;
    uint4 rays;
    float4 reach;
    uint hit_shadows;
    uint bounces;
    uint water;
    uint reference;
    Air* air;
    Indirect* indirect;
    Contact* contact;
    Pages* pages;
    Rubber rubber;
    uint tests;
    float lod;
    float4* own;
    float4* grids;
    float3 level_a;
    float level_mix;
    float3 level_b;
    float level_min;
    float2 level_px;
    float2 level_time;
    uint lifts;
    uint thin;
    float hair;
    float sun_disc;
    float fog_own;
    float sky_look;
    float fog_sky;
    float fog_fade;
    float fog_back;
    float see_plants;
};
float seen_through(Frame* f, uint flags) {
    return (flags & I_WIND) != 0 ? max(f->see_through, f->see_plants) : f->see_through;
}
float pixel_size(Frame* f) { return 1 / (f->lod_px * f->lod); }
bool saves(Frame* f, uint what) { return (f->tests & what) == 0; }
bool saves(Frame* f, uint2 what) { return (f->tests_b & what.y) == 0; }

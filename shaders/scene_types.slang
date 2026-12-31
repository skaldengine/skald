#pragma once
#include "scene_ref.slang"
#include "lamp_types.slang"
#include "air_types.slang"
#include "contact_types.slang"
#include "plan_types.slang"
#include "face.slang"
#include "rubber_types.slang"
#include "indirect_types.slang"
#include "material_types.slang"
#include "mesh_types.slang"
#include "shadow_types.slang"
#include "common_clear.slang"

static const uint NONE = 0xffffffff;

struct Instance {
    float4 m0, m1, m2;
    float4 p0, p1, p2;
    Ref<SkinnedVertex> skinned;
    uint mesh;
    uint flags;
    float scale;
    float snow;
    float glow;
    float variation;
    float4 tint;
    float lod_bias;
    float dissolve;
    Ref<uint> materials;
    float4 origin;
    uint rt_first;
    float lod_error;
    float2 wet;
    Ref<Face> face;
    Ref<Decal> decals;
    MeshRef<uint> rays;
    uint channels;
    uint scars;
    uint dirt;
    float lift;
    uint own;
    float reach;
};
static const uint I_TERRAIN = 1;
static const uint I_LEAKS = 2;
static const uint I_WIND = 4;
static const uint I_CUT = 8;
static const uint I_HOLES = 16;
static const uint I_LAND = 1u << 24;
static const uint I_LAMP = 32;
static const uint I_STRETCHED = 1u << 23;
static const uint I_UNSEEN = 1u << 25;
static const uint I_OWN = 1u << 27;
static const uint I_MOVED = 1u << 28;
static const uint I_STICKER = 1u << 30;
static const uint I_SHEER = 1u << 31;
static const float STICKER_MOST = .10;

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
struct MistMap {
    float4 cells_at;
    float4 rays_at;
    uint cells[1024];
    uint rays[1024];
};

struct Fall {
    float3 top;
    float width;
    float3 base;
    float speed;
    float2 dir;
    float2 pad;
};

struct Frame {
    Ref<Instance> instances;
    Ref<Mesh> meshes;
    Ref<Material> materials;
    Ref<Light> lights;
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
    Ref<Fire> fires;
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
    Ref<Mist> mists;
    uint mists_n;
    float fog_far;
    uint moss_base, moss_norm, moss_orm;
    uint falls_n;
    Ref<Fall> falls;
    Ref<Tread> treads;
    uint treads_n;
    float squeeze;
    float3 origin;
    uint damp_map;
    float4 damp_area;
    CLEAR_FRAME
    Ref<Lamps> lamps;
    Ref<Plan> plan;
    uint4 rays;
    float4 reach;
    uint hit_shadows;
    uint bounces;
    uint water;
    uint reference;
    Ref<Air> air;
    Ref<Indirect> indirect;
    Ref<Contact> contact;
    Ref<Pages> pages;
    Rubber rubber;
    uint tests;
    float lod;
    Ref<float4> own;
    Ref<float4> grids;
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
    Ref<Shades> shades;
    Ref<MistMap> mist_map;
};

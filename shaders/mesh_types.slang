#pragma once
#include "scene_ref.slang"

struct Vertex {
    float3 pos;
    uint normal;
    uint tangent;
    float2 uv;
    uint color;
};
struct Cluster {
    float4 sphere;
    float4 lod_sphere;
    float4 uv;
    uint cone;
    uint vert_off;
    uint tri_off;
    uint counts;
    float lod_error;
    float parent_error;
    uint child;
    uint grow;
};
static const uint FINEST = 0xffffffff;
static const uint HERE = 0xfffffffe;
struct Node {
    float4 sphere;
    float4 lod_sphere;
    float error;
    uint first;
    uint count;
    uint page;
};
static const uint GROUP = 0x80000000;
struct MeshCorner {
    uint2 pos;
    uint frame;
    uint uv;
    uint color;
};
struct Pages {
    Ref<uint> table;
    Ref<uint> feed;
    Ref<uint> asked;
    MeshRef<uint> chunks[64];
};
struct SkinnedVertex {
    float3 pos;
    uint normal;
    float3 prev;
    uint tangent;
};

struct Mesh {
    MeshRef<Cluster> clusters;
    MeshRef<uint> data;
    MeshRef<Node> nodes;
    Ref<uint> materials;
    MeshRef<Vertex> verts;
    MeshRef<uint> cverts;
    MeshRef<uint> ctris;
    MeshRef<uint> rt_idx;
    MeshRef<uint> rt_mat;
    float4 sphere;
    int3 grid_min;
    float grid;
    uint page_first;
    uint page_count;
    uint node_count;
    float rt_error;
};

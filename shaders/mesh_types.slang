// Netze auf der Karte: Cluster, Baum, Seiten. Der Aufbau muss zu crates/skald-asset/src/types.rs passen.
#pragma once
#include "scene_ref.slang"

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
    uint grow; // Halme und Blätter: wie sie auf die gröbere Stufe zuwachsen, siehe cluster_grow.slang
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
struct MeshCorner {
    uint2 pos;
    uint frame;
    uint uv;
    uint color;
};
/// Speicher der Seiten. `table` nennt zu jeder Seite ihren Platz, NONE = nicht da
struct Pages {
    Ref<uint> table;
    Ref<uint> feed; // wie dringend jede Seite in diesem Bild gebraucht wird, 0 = nicht
    Ref<uint> asked; // welche das sind
    MeshRef<uint> chunks[64];
};
struct SkinnedVertex {
    float3 pos;
    uint normal;
    float3 prev;
    uint tangent;
};

struct Mesh {
    MeshRef<Cluster> clusters; // Block, der immer da ist. Seine Verweise zählen ab `data`
    MeshRef<uint> data;
    MeshRef<Node> nodes;
    Ref<uint> materials;
    MeshRef<Vertex> verts; // ab hier nur Figuren: gemeinsame Ecken und Listen darüber
    MeshRef<uint> cverts;
    MeshRef<uint> ctris;
    MeshRef<uint> rt_idx;
    MeshRef<uint> rt_mat;
    float4 sphere;
    int3 grid_min;
    float grid;
    uint page_first; // erste Seite in `Pages::table`
    uint page_count;
    uint node_count;
    float rt_error;
};

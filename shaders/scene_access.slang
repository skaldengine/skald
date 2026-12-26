#pragma once
#include "images.slang"
#include "scene_savings.slang"
#include "scene_types.slang"

typealias Scene = View<Frame>;
typealias InstanceView = View<Instance>;
typealias MeshView = View<Mesh>;
typealias MaterialView = View<Material>;
typealias AirView = View<Air>;
typealias LampsView = View<Lamps>;
typealias VertexView = View<Vertex>;
typealias SkinnedView = View<SkinnedVertex>;

[ForceInline] Scene scene(Ref<Frame> f) { return view(f); }
[ForceInline] InstanceView instance(Scene f, uint i) { return view(f.instances, i); }
[ForceInline] MeshView mesh(Scene f, uint i) { return view(f.meshes, i); }
[ForceInline] MaterialView material(Scene f, uint i) { return view(f.materials, i); }
[ForceInline] VertexView vertex(MeshView m, uint i) { return view(m.verts, i); }
[ForceInline] SkinnedView skinned(InstanceView i, uint v) { return view(i.skinned, v); }
[ForceInline] AirView air(Scene f) { return view(f.air); }
[ForceInline] LampsView lamps(Scene f) { return view(f.lamps); }
[ForceInline] Light lamp(Scene f, uint i) { return f.lights[i]; }

#ifdef WEB
struct ChunkList {
    uint at;
    __subscript(uint i) -> MeshRef<uint> {
        [ForceInline] get { return SCENE_TABLE.Load<MeshRef<uint>>(at + i * 8); }
    }
};
struct PagesView { ChunkList chunks; };
static const uint CHUNKS_BEGIN = 24;
PagesView pages(Scene f) { return { { f.pages.at + CHUNKS_BEGIN } }; }
#else
typealias PagesView = Pages*;
[ForceInline] PagesView pages(Scene f) { return f.pages; }
#endif

float seen_through(Scene f, uint flags) {
    return (flags & I_WIND) != 0 ? max(f.see_through, f.see_plants) : f.see_through;
}
float pixel_size(Scene f) { return 1 / (f.lod_px * f.lod); }
bool cut(Scene f, uint k) { return (f.tests_b >> (8 + k) & 1) != 0; }
bool saves(Scene f, uint what) { return (f.tests & what) == 0; }
bool saves(Scene f, uint2 what) { return (f.tests_b & what.y) == 0; }

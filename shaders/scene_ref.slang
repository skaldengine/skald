#pragma once

#ifdef WEB
[[vk::binding(0, 0)]] ByteAddressBuffer SCENE_TABLE;
[[vk::binding(1, 0)]] ByteAddressBuffer MESH_TABLE;
struct PassBlock {
    uint4 words[8];
};
[[vk::binding(2, 0)]] ConstantBuffer<PassBlock> PASS_BLOCK;

struct Ref<T> {
    uint at, high;
    __subscript(uint i) -> T {
        [ForceInline] get { return SCENE_TABLE.Load<T>(at + i * uint(sizeof(T))); }
    }
};
struct MeshRef<T> {
    uint at, high;
    __subscript(uint i) -> T {
        [ForceInline] get { return MESH_TABLE.Load<T>(at + i * uint(sizeof(T))); }
    }
};
typealias View<T> = T;
typealias Address = uint2;

bool given<T>(Ref<T> r) { return (r.at | r.high) != 0; }
bool given<T>(MeshRef<T> r) { return (r.at | r.high) != 0; }
Ref<T> nothing<T>() { return { 0, 0 }; }
MeshRef<T> nothing_near<T>() { return { 0, 0 }; }
T view<T>(Ref<T> r) { return r[0]; }
T view<T>(Ref<T> r, uint i) { return r[i]; }
T view<T>(MeshRef<T> r, uint i) { return r[i]; }
float4 after<T>(Ref<T> r, uint n) { return SCENE_TABLE.Load<float4>(r.at + n * uint(sizeof(T))); }
V row_as<V, T>(Ref<T> r, uint n) { return SCENE_TABLE.Load<V>(r.at + n * uint(sizeof(T))); }
V view_as<V, T>(Ref<T> r) { return SCENE_TABLE.Load<V>(r.at); }

#define PASS(T) static T pc = reinterpret<T>(PASS_BLOCK.words)
#define ONE(r) r[0]
#define NTH(r, i) r[i]
float4 upright(float4 p) { return float4(p.x, -p.y, p.zw); }
#define PLACED(p) upright(p)
#else
typealias Ref<T> = T*;
typealias MeshRef<T> = T*;
typealias View<T> = T*;
typealias Address = uint64_t;

[ForceInline] bool given<T>(T* r) { return r != nullptr; }
[ForceInline] T* nothing<T>() { return nullptr; }
[ForceInline] T* nothing_near<T>() { return nullptr; }
[ForceInline] T* view<T>(T* r) { return r; }
[ForceInline] T* view<T>(T* r, uint i) { return r + i; }
[ForceInline] float4 after<T>(T* r, uint n) { return *(float4*)(r + n); }
[ForceInline] V row_as<V, T>(T* r, uint n) { return *(V*)(uint64_t(r) + n * sizeof(T)); }
[ForceInline] V* view_as<V, T>(T* r) { return (V*)r; }

#define PASS(T) [[vk::push_constant]] T pc
#define ONE(r) r
#define NTH(r, i) (r + i)
#define PLACED(p) p
#endif

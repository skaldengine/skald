#pragma once

#ifdef WEB
[[vk::binding(0, 0)]] ByteAddressBuffer SCENE_TABLE;
[[vk::binding(1, 0)]] ByteAddressBuffer MESH_TABLE;
[[vk::binding(2, 0)]] ByteAddressBuffer PASS_TABLE;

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
T view<T>(Ref<T> r) { return r[0]; }
T view<T>(Ref<T> r, uint i) { return r[i]; }
T view<T>(MeshRef<T> r, uint i) { return r[i]; }
float4 after<T>(Ref<T> r, uint n) { return SCENE_TABLE.Load<float4>(r.at + n * uint(sizeof(T))); }

#define PASS(T) static T pc = PASS_TABLE.Load<T>(0)
#else
typealias Ref<T> = T*;
typealias MeshRef<T> = T*;
typealias View<T> = T*;
typealias Address = uint64_t;

[ForceInline] bool given<T>(T* r) { return r != nullptr; }
[ForceInline] T* view<T>(T* r) { return r; }
[ForceInline] T* view<T>(T* r, uint i) { return r + i; }
[ForceInline] float4 after<T>(T* r, uint n) { return *(float4*)(r + n); }

#define PASS(T) [[vk::push_constant]] T pc
#endif

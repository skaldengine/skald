// Lichtspeicher: Welches Licht auf eine Stelle der Welt fällt, auch wenn die Kamera sie nicht sieht. Eine Streutabelle
// aus Zellen, der Schlüssel ist Ort, Richtung der Fläche und ob sie drinnen liegt. Wer fragt, hält die Zelle am Leben;
// beleuchtet wird sie in cache_update.slang. Idee: Gautron 2020, Sousa 2025.
#pragma once
#include "ambient.slang"
#include "common.slang"
#include "math.slang"
#include "noise.slang"

static const uint CACHE_TRY = 8; // so viele Plätze weit wird gesucht
static const uint CACHE_NONE = 0xffffffff;

struct CacheKey {
    uint2 at;
    uint key, slot;
    float size;
    float3 in_; // 0 bis 1 in der Zelle
};
float cache_size(uint level) { return .25 * float(1u << level); }
/// j: verwischt die Grenze zwischen zwei Größen
uint cache_level(Frame* f, float3 p, float j) {
    return uint(clamp(log2(max(length(p - f->cam) / 9, 1)) + j, 0, 7));
}
/// inside: 1 = drinnen. Wer an einer dünnen Wand fragt, bekommt so nie das Licht von der anderen Seite
CacheKey cache_key(Frame* f, float3 p, float3 n, uint level, uint inside) {
    CacheKey k;
    k.size = cache_size(level);
    // Ein wenig vor die Fläche: Wände auf der Grenze zweier Zellen gehören dann nur zu einer
    float3 q = (p + n * .02 - f->origin) / k.size, c = floor(q);
    k.in_ = saturate((p - f->origin) / k.size - c);
    uint3 i = uint3(int3(c) + 524288) & 0xfffff;
    k.at = uint2(i.x | i.y << 20, i.y >> 12 | i.z << 8 | level << 28);
    float3 a = abs(n);
    uint side = a.y >= a.x && a.y >= a.z ? (n.y > 0 ? 0 : 1) : a.x > a.z ? (n.x > 0 ? 2 : 3) : (n.z > 0 ? 4 : 5);
    side = side * 2 + inside;
    uint h = pcg(k.at.x + pcg(k.at.y + pcg(side)));
    k.slot = h & (CACHE_N - 1);
    k.key = max(pcg(k.at.y ^ pcg(k.at.x * 31 + side * 977)), 1);
    return k;
}
uint cache_find(Indirect* g, CacheKey k) {
    for (uint i = 0; i < CACHE_TRY; i++) {
        uint s = (k.slot + i) & (CACHE_N - 1), v = g->keys[s];
        if (v == k.key) return s;
        if (v == 0) break;
    }
    return CACHE_NONE;
}
uint cache_spot(float3 a) {
    uint3 v = uint3(saturate(a) * 1023);
    return v.x | v.y << 10 | v.z << 20;
}
/// Licht einer Zelle, a: Zahl der Messungen, 0 = noch keines
float4 cache_light(Indirect* g, uint s) {
    uint2 v = g->cells[s].light;
    return float4(f16tof32(v.x & 0xffff), f16tof32(v.x >> 16), f16tof32(v.y & 0xffff), f16tof32(v.y >> 16));
}
uint2 cache_pack(float3 c, float n) {
    c = clamp(c, 0, 60000);
    return uint2(f32tof16(c.r) | f32tof16(c.g) << 16, f32tof16(c.b) | f32tof16(n) << 16);
}
/// Zelle suchen, sonst eine anlegen. CACHE_NONE: Hier ist alles voll
uint cache_claim(Frame* f, CacheKey k, float3 n) {
    Indirect* g = f->indirect;
    for (uint i = 0; i < CACHE_TRY; i++) {
        uint s = (k.slot + i) & (CACHE_N - 1), v = g->keys[s];
        if (v == 0) {
            InterlockedCompareExchange(g->keys[s], 0, k.key, v);
            if (v == 0) {
                g->seen[s] = f->number;
                Spot3 c = { k.at, cache_spot(k.in_), pack_n(n), uint2(0) };
                g->cells[s] = c;
                return s;
            }
        }
        if (v == k.key) return s;
    }
    return CACHE_NONE;
}
/// Jemand fragt nach dieser Stelle: Sie bleibt am Leben, und mal um mal wandert der gemessene Punkt durch die Zelle
void cache_touch(Frame* f, uint s, CacheKey k, float3 n, float r) {
    Indirect* g = f->indirect;
    uint age = f->number - g->seen[s];
    if (age == 0) return;
    g->seen[s] = f->number;
    // Solange niemand fragte, hat auch niemand gemessen: Je länger, desto weniger zählt das alte Licht gegen neues
    if (age > 8) {
        float4 c = cache_light(g, s);
        float most = clamp(240.0 / age, 4, 64);
        if (c.a > most) g->cells[s].light = cache_pack(c.rgb, most);
    }
    if (r > .25) return;
    g->cells[s].in_ = cache_spot(k.in_);
    g->cells[s].normal = pack_n(n);
}
/// Beleuchtung / PI an einer Stelle der Welt. false: Der Speicher weiß es noch nicht. keep: Die Zelle anlegen und am
/// Leben halten. Das tun nur Strahlen für das Bild, sonst hielte der Speicher sich selbst wach und liefe voll
bool cache_read(Frame* f, float3 p, float3 n, inout uint s, out float3 e, bool keep = true) {
    e = 0;
    Indirect* g = f->indirect;
    if (g->on == 0) return false;
    uint level = cache_level(f, p, rnd(s) * .5);
    // Bis zu einer halben Zelle daneben fragen: So verschwimmen die Grenzen
    float3 t, b;
    basis(n, t, b);
    float2 j = (float2(rnd(s), rnd(s)) - .5) * cache_size(level);
    uint inside = indoor_at(f, p) > .5 ? 1 : 0;
    CacheKey k = cache_key(f, p, n, level, inside);
    uint own = keep ? cache_claim(f, k, n) : cache_find(g, k);
    if (keep && own != CACHE_NONE) cache_touch(f, own, k, n, rnd(s));
    uint next = cache_find(g, cache_key(f, p + t * j.x + b * j.y, n, level, inside));
    float4 c = next != CACHE_NONE ? cache_light(g, next) : float4(0);
    if (c.a < 2 && own != CACHE_NONE) c = cache_light(g, own);
    e = c.rgb;
    return c.a >= 1;
}

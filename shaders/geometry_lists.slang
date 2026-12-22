// Was alle Schritte der Geometrie teilen: Befehls- und Clusterlisten, ihre Grenzen, der Mittelpunkt einer Hülle.
#pragma once
#include "common.slang"
#include "math.slang"

struct Lists {
    // Indirekte Befehle: [0] Cluster-Prüfung, [3] zweite Prüfung, [6] Zeichnen 1, [9] Zeichnen 2,
    // Zähler: [12] Chunks, [13] sichtbar 1, [14] zurückgestellt, [15] sichtbar 2, [16] Dreiecke
    // Blätter und Aufgelöstes brauchen einen Fragment-Shader, der Pixel verwirft: [20] sichtbar 1, [21] sichtbar 2,
    // [22] Zeichnen 1, [25] Zeichnen 2
    uint args[32];
};
struct Push {
    Frame* f;
    Lists* l;
    uint2* chunks;
    uint2* visible;
    uint2* retry;
    uint2* work;
    uint hzb;
    uint hzb_mips;
    uint2 hzb_size;
    uint phase; // 1 = zweiter Durchgang, 2 = ausgeschnittene Cluster
    uint work_count;
    uint vis;
    uint2 size;
    uint dst[5];
};
[[vk::push_constant]] Push pc;

static const uint MAX_CHUNKS = 65535;
static const uint MAX_CLUSTERS = 524288;
static const uint MAX_CUT = 196608; // stehen in derselben Liste von hinten
static const uint MAX_SOLID = MAX_CLUSTERS - MAX_CUT;

/// Mittelpunkt einer Hüllkugel in der Welt. Figuren sind schon verformt, dort zählt ihr Standort
float3 obj_center(Instance* i, float4 s) {
    return i->skinned != nullptr ? i->origin.xyz + s.xyz * i->origin.w : xform(i->m0, i->m1, i->m2, s.xyz);
}

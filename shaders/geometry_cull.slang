// Auswahl auf der GPU: welche Chunks und Cluster gezeichnet werden, erst gegen das letzte Bild, dann gegen das neue.
#pragma once
#include "geometry_lists.slang"

/// Figuren können sich strecken und drehen: großzügigere Hülle
float slack(Instance* i, Mesh* m) { return i->skinned != nullptr ? m->sphere.w * i->scale * 1.2 : 0; }

/// Projizierter Fehler in Pixeln, konservativ aus dem nächsten Punkt der Hüllkugel
float err_px(Instance* i, float4 sphere, float err) {
    float3 c = obj_center(i, sphere);
    float d = max(length(c - pc.f->cam) - sphere.w * i->scale, pc.f->near);
    return err * i->scale * pc.f->lod_px * i->lod_bias / d;
}
/// Liegt die Kugel im Blickfeld?
bool in_frustum(float3 c, float r) {
    for (int k = 0; k < 5; k++)
        if (dot(pc.f->frustum[k].xyz, c) + pc.f->frustum[k].w < -r) return false;
    return true;
}

/// Listen leeren, Gruppenzahlen der indirekten Befehle auf 1
[shader("compute")] [numthreads(1, 1, 1)]
void reset(uint3 id: SV_DispatchThreadID) {
    for (int i = 0; i < 32; i++) pc.l->args[i] = 0;
    pc.l->args[1] = pc.l->args[2] = 1;
    pc.l->args[4] = pc.l->args[5] = 1;
    pc.l->args[8] = 1;
    pc.l->args[11] = 1;
    pc.l->args[24] = 1;
    pc.l->args[27] = 1;
}

/// Die CPU liefert nur Instanzen im Blickfeld, zerlegt in Häppchen zu 32 Chunks: Ein Haus aus Millionen Dreiecken
/// beschäftigt so viele Kerne statt eines einzigen.
[shader("compute")] [numthreads(32, 1, 1)]
void cull_instances(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint n = g.y * 4096 + g.x;
    if (n >= pc.work_count) return;
    uint2 w = pc.work[n];
    uint k = w.y + t;
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    if (k >= m->chunk_count) return;
    Chunk* c = m->chunks + k;
    float3 wc = obj_center(i, c->sphere);
    float r = c->sphere.w * i->scale;
    float d = length(wc - pc.f->cam), e = i->scale * pc.f->lod_px * i->lod_bias;
    // Kein Cluster darin kann passen: alles zu grob oder alles feiner als nötig
    if (i->skinned != nullptr) {
        if (c->min_error > i->lod_error || c->max_parent <= i->lod_error) return;
    } else if (c->min_error * e / (d + r) > 1
        || (c->max_parent < 1e30 && c->max_parent * e / max(d - r, pc.f->near) <= 1))
        return;
    if (!in_frustum(wc, r + slack(i, m))) return;
    uint at;
    InterlockedAdd(pc.l->args[12], 1, at);
    if (at >= MAX_CHUNKS) return;
    pc.chunks[at] = uint2(w.x, k);
    InterlockedMax(pc.l->args[0], at + 1);
}

/// true = verdeckt. Prüft die Hüllkugel gegen die Tiefenpyramide (kleinster Wert = am weitesten weg).
bool occluded(float3 c, float r, bool prev) {
    float4x4 vp = prev ? pc.f->vp_prev : pc.f->vp_clean;
    float3 cam = prev ? pc.f->cam_prev : pc.f->cam;
    float3 d = c - cam;
    float dist = length(d);
    if (dist <= r * 1.05 + pc.f->near) return false;
    float4 q = mul(vp, float4(c, 1));
    if (q.w <= r) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    float2 ext =
        r / sqrt(max(q.w * q.w - r * r, 1e-6)) * float2(length(float3(vp[0].xyz)), length(float3(vp[1].xyz))) * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(pc.hzb_size);
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    if (mip >= pc.hzb_mips) return false;
    Texture2D<float4> h = T2[pc.hzb];
    float z = min(min(h.SampleLevel(S_MIN, lo, mip).x, h.SampleLevel(S_MIN, hi, mip).x),
        min(h.SampleLevel(S_MIN, float2(lo.x, hi.y), mip).x, h.SampleLevel(S_MIN, float2(hi.x, lo.y), mip).x));
    return pc.f->near / max(q.w - r, pc.f->near) < z;
}
/// Muss der Fragment-Shader Pixel verwerfen können?
bool is_cut(Instance* i, Cluster* c) {
    if ((i->flags & (I_CUT | I_HOLES)) != I_CUT) return (i->flags & I_HOLES) != 0;
    return (pc.f->materials[i->materials[c->counts >> 16]].flags & M_CUT) != 0;
}
/// Einen Cluster in die Liste schreiben. Zähler über die ganze Welle zusammenfassen: feste Adressen, ein Zugriff statt
/// vieler
void push(uint2 v, uint n1, uint n2, uint a, bool second, bool cut) {
    uint n = WaveActiveCountBits(true), at;
    if (WaveIsFirstLane()) InterlockedAdd(pc.l->args[second ? n2 : n1], n, at);
    at = WaveReadLaneFirst(at);
    if (WaveIsFirstLane()) {
        InterlockedMax(pc.l->args[a], min(at + n, 256u));
        InterlockedMax(pc.l->args[a + 1], (at + n - 1) / 256 + 1);
    }
    uint total = at + WavePrefixCountBits(true) + (second ? pc.l->args[n1] : 0);
    if (total < (cut ? MAX_CUT : MAX_SOLID)) pc.visible[cut ? MAX_CLUSTERS - 1 - total : total] = v;
}
void emit(uint2 v, uint tris, bool second, bool cut) {
    if (cut)
        push(v, 20, 21, second ? 25 : 22, second, true);
    else
        push(v, 13, 15, second ? 9 : 6, second, false);
    uint n = WaveActiveSum(tris);
    if (WaveIsFirstLane()) InterlockedAdd(pc.l->args[16], n);
}

/// Detailgrad, Blickfeld, Rückseite, Verdeckung im letzten Bild. Verdecktes wird zurückgestellt
[shader("compute")] [numthreads(64, 1, 1)]
void cull_clusters(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint2 w = pc.chunks[g.x];
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    Chunk* k = m->chunks + w.y;
    if (t >= k->count) return;
    uint ci = k->first + t;
    Cluster* c = m->clusters + ci;
    if (i->skinned != nullptr) {
        if (c->lod_error > i->lod_error || c->parent_error <= i->lod_error) return;
    } else if (err_px(i, c->lod_sphere, c->lod_error) > 1)
        return;
    else if (c->parent_error < 1e30 && err_px(i, c->parent_sphere, c->parent_error) <= 1)
        return;
    if ((i->flags & I_GLASS) != 0 && (pc.f->materials[i->materials[c->counts >> 16]].flags & M_GLASS) != 0) return;
    uint tris = c->counts >> 8 & 0xff;
    bool soft = i->skinned != nullptr || (i->flags & (I_TERRAIN | I_WIND)) != 0;
    float3 wc = obj_center(i, c->sphere);
    float r = c->sphere.w * i->scale;
    if (i->skinned != nullptr) {
        emit(uint2(w.x, ci), tris, false, is_cut(i, c));
        return;
    }
    r += soft ? .25 : 0;
    if (!in_frustum(wc, r)) return;
    if (!soft && (pc.f->materials[i->materials[c->counts >> 16]].flags & M_TWO_SIDED) == 0) {
        int4 q = (int4(uint4(c->cone, c->cone >> 8, c->cone >> 16, c->cone >> 24) & 255) ^ 128) - 128;
        // 127 = keine gemeinsame Richtung. Achse wäre dann 0 und der Vergleich mit NaN je nach Treiber verschieden.
        float3 ax = normalize(float3(.00001, 0, 0)
            + float3(dot(i->m0.xyz, float3(q.xyz)), dot(i->m1.xyz, float3(q.xyz)), dot(i->m2.xyz, float3(q.xyz))));
        float3 v = wc - pc.f->cam;
        if (q.w < 127 && dot(v, ax) >= q.w / 127.0 * length(v) + r) return;
    }
    if (pc.f->reset == 0) {
        float3 pw = xform(i->p0, i->p1, i->p2, c->sphere.xyz);
        if (occluded(pw, r, true)) {
            uint at;
            InterlockedAdd(pc.l->args[14], 1, at);
            if (at < MAX_CLUSTERS) {
                pc.retry[at] = uint2(w.x, ci);
                InterlockedMax(pc.l->args[3], at / 64 + 1);
            }
            return;
        }
    }
    emit(uint2(w.x, ci), tris, false, is_cut(i, c));
}

/// Zurückgestelltes noch einmal gegen die neue Tiefe prüfen
[shader("compute")] [numthreads(64, 1, 1)]
void cull_again(uint3 id: SV_DispatchThreadID) {
    if (id.x >= min(pc.l->args[14], MAX_CLUSTERS)) return;
    uint2 v = pc.retry[id.x];
    Instance* i = pc.f->instances + v.x;
    Cluster* c = (pc.f->meshes + i->mesh)->clusters + v.y;
    float r = c->sphere.w * i->scale + ((i->flags & (I_TERRAIN | I_WIND)) != 0 ? .25 : 0);
    if (!occluded(obj_center(i, c->sphere), r, false)) emit(v, c->counts >> 8 & 0xff, true, is_cut(i, c));
}

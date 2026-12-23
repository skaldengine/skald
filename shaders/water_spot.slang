// Ein Bildpunkt Wasser: alles, was die Teile der Beleuchtung über ihn wissen müssen, einmal gelesen.
#pragma once
#include "math.slang"
#include "view.slang"
#include "water_types.slang"
#include "water_waves.slang"

struct Spot {
    int2 px;
    float2 uv;
    float3 d; // Blickrichtung
    float z, bed_z; // Tiefenwert der Oberfläche und des Untergrunds dahinter
    float3 p, bed; // Ort der Oberfläche und des Untergrunds
    float dist; // Abstand zur Kamera
    float pxm; // Meter je Bildpunkt
    float3 n; // Normale ohne Wellen
    float half; // halbe Breite des Bandes
    float id; // Nummer des Wassers + 1
    float2 flow; // Strömung in Metern je Sekunde
    float speed;
    float steep; // 0 = eben, 1 = senkrecht
    float edge; // 1 = Rand des Wassers
    float4 place; // Lage im Band: quer, längs, gefallene Meter, Unruhe
    float4 sim; // Strömung aus der Simulation, siehe river_at
    float sim_k; // wie weit sie hier gilt
    float thick; // Wasser bis zum Untergrund in Metern
    bool live; // bewegtes Wasser: dann gelten auch die letzten vier
    bool fine; // liegt im Fenster
    float2 rest; // Ort ohne die Verschiebung durch die Dünung
    float sea; // Anteil des offenen Wassers
    float2 wash; // frischer und alter Schaum
};

/// Bewegtes Wasser: Schaum und Strömung stehen im Fenster
void alive(inout Spot s, float sea, float2 flow) {
    Tide* t = pc.s->tide;
    s.live = true;
    s.rest = s.place.xy;
    s.place = 0;
    s.half = 1;
    s.sea = sea;
    s.sim_k = 0;
    s.flow = flow;
    s.fine = uint(s.id + .5) - 1 == t->main && covers(t, s.p.xz);
    if (s.fine) {
        float2 u = in_window(t, s.p.xz);
        s.flow = T2[t->stream].SampleLevel(S_LINEAR, u, 0).xy;
        s.wash = T2[t->wash].SampleLevel(S_LINEAR, u, 0).xy;
        s.n = float3(0, 1, 0);
    }
    s.speed = length(s.flow);
}

Spot spot_at(Frame* f, int2 px, float2 uv, float3 d, float z) {
    Spot s = {};
    s.px = px;
    s.uv = uv;
    s.d = d;
    s.z = z;
    float4 nn = T2[pc.s->wnormal].Load(int3(px, 0));
    float4 fl = T2[pc.s->wflow].Load(int3(px, 0));
    s.id = nn.w;
    s.half = max(nn.z, .1);
    s.p = world_of(f, uv, z);
    s.n = oct_dec(nn.xy);
    s.dist = length(s.p - f->cam);
    s.pxm = s.dist / f->lod_px / 2.2 / max(abs(d.y), .12);
    s.steep = saturate(fl.z);
    s.edge = fl.w;
    s.place = T2[pc.s->wuv].Load(int3(px, 0));
    float k;
    s.sim = river_at(s.p.xz, k);
    s.sim_k = k * smoothstep(.45, .25, s.steep);
    s.flow = lerp(fl.xy, s.sim.xy, s.sim_k);
    s.speed = s.steep < .42 ? length(s.flow) : length(fl.xy);
    s.bed_z = T2[pc.s->depth].Load(int3(px, 0)).x;
    s.bed = s.bed_z > 0 ? world_of(f, uv, s.bed_z) : s.p + d * 60;
    s.thick = max(s.p.y - s.bed.y, 0) * (1 - s.steep) + length(s.bed - s.p) * s.steep;
    if (pc.s->tide != nullptr && pc.w[uint(s.id + .5) - 1].verts == nullptr) alive(s, nn.z, fl.xy);
    return s;
}

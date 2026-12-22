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
};

Spot spot_at(Frame* f, int2 px, float2 uv, float3 d, float z) {
    Spot s;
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
    return s;
}

// Was alle Durchgänge des Wassers teilen: Daten vom Programm und Maße der Wellenfelder.
#pragma once
#include "common.slang"
#include "water_live.slang"

/// edge: 1 = Rand des Wassers, der Vorhang eines Falls reicht darüber hinaus. drop: gefallene Meter. turb: Unruhe
/// hinter einem Fall. half: halbe Breite
struct WVert {
    float3 pos;
    float steep;
    float2 flow;
    float2 uv;
    float edge;
    float drop;
    float turb;
    float half;
};
struct Water {
    WVert* verts;
    uint cols, rows; // Band eines Flusses, leer bei einem See
    float3 pos;
    float waves;
    float2 size;
    float clear;
    float foam;
    float3 color;
    float murk;
    float3 absorb;
    float speed;
    float rain; // Tropfen, die darauf fallen
    float bound; // 1: nur, wo die Karte des Wasserstands diesen See zeigt
};
struct Set {
    uint depth, normal, sun, hdr_in, hdr_out, motion_out, fog;
    uint wdepth, wflow, wnormal, wuv, prev_hdr, prev_depth;
    uint3 wave_a, wave_b; // je Kaskade: Auslenkung, Steigung
    uint ripple;
    float2 ripple_pos;
    float ripple_size;
    float under;
    uint river, ground;
    Fall* falls;
    uint falls_n;
    uint mask_out;
    uint above; // Nummer des Wassers über der Kamera
    uint own; // Zeile des ersten Gewässers in der Tabelle für Shader des Spiels, 0 = keins hat einen
    Tide* tide; // bewegtes Wasser, sonst leer
    uint lace; // Muster des Schaums
    float eye_level; // Spiegel über oder knapp unter der Kamera, sonst weit unten
};
struct Push {
    Frame* f;
    Water* w;
    float2* h0;
    Set* s;
    uint id, count, src, dst, dir;
    float patch_size;
    float2 corner;
    float2 shift;
};
[[vk::push_constant]] Push pc;
static const uint N = 256;
/// Kantenlängen der drei Wellenfelder. Nicht ganzzahlig zueinander, damit sich nichts sichtbar wiederholt
static const float3 PATCH = float3(61, 17.3, 4.7);

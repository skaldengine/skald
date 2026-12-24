// Was Himmelskarte, Volumennebel und Zusammenführen teilen: Daten vom Programm und Einteilung der Nebelschichten.
#pragma once
#include "common.slang"

struct Push {
    Frame* f;
    uint depth, albedo, normal, material, emissive, diff, spec, sun, fog, out_hdr;
    uint hist;
    uint out_fog;
    uint3 fog_size;
    uint sky_out;
    uint2 sky_size;
    uint hzb;
    uint motion; // zum Schreiben
    float hzb_level; // Stufe, deren Punkte so groß sind wie eine Nebelzelle
    uint out_mask;
    uint skin; // gestreutes Licht auf Haut, NONE = keines
    // Nur für own_light_step.slang: erste Zeile der Beleuchtungen des Spiels, gemessene Belichtung, wie viele es sind
    uint style;
    float* expo;
    uint styles;
};
[[vk::push_constant]] Push pc;

/// Tiefe einer Nebelschicht (s von 0 bis 1) und zurück. Vorn liegen die Schichten dichter
float slice_z(float s) { return pc.f->fog_far * pow(s, 2.2); }
float z_slice(float z) { return pow(saturate(z / pc.f->fog_far), 1 / 2.2); }

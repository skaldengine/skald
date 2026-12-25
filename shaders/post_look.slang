#pragma once

struct Look {
    float bloom, grain, aberration, vignette;
    float brightness, gamma;
    float backdrop;
    float vision_strength;
    uint vision;
    uint hdr;
    float peak, paper;
};
float headroom(Look* l) { return l->hdr != 0 ? max(l->peak / l->paper, 1) : 1; }

// Worin ein Blick gerade steckt: Körper aus Glas, auch ineinander.
#pragma once
#include "common.slang"

/// Körper, in denen der Weg gerade steckt. Der dichteste gilt: So darf Wein in der Wand der Flasche beginnen
struct Media {
    uint2 e[4]; // Material + 1, Ding
    uint top(Frame* f) {
        uint b = 0;
        float ior = 1;
        for (uint k = 0; k < 4; k++) {
            if (e[k].x == 0) continue;
            float i = f->materials[e[k].x - 1].glass.ior;
            if (i > ior || b == 0) {
                b = k + 1;
                ior = i;
            }
        }
        return b;
    }
    [mutating]
    void add(uint2 v) {
        for (uint k = 0; k < 4; k++)
            if (e[k].x == 0) {
                e[k] = v;
                return;
            }
    }
    [mutating]
    bool drop(uint2 v) {
        for (uint k = 0; k < 4; k++)
            if (all(e[k] == v)) {
                e[k] = 0;
                return true;
            }
        return false;
    }
};

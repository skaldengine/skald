#pragma once
#include "common.slang"

struct Media {
    uint2 e[4];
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

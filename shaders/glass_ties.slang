#pragma once

float gap_at(float t) { return 1e-4 + t * 2e-6; }

struct Ties {
    uint2 who[3];
    uint n;
    float until;
    bool counted(uint id, uint prim, bool front, float2 bc) {
        bool rim = min(min(bc.x, bc.y), 1 - bc.x - bc.y) < 1e-4;
        for (uint k = 0; k < n; k++)
            if (who[k].x >> 1 == id && (who[k].y == prim || (who[k].x & 1) != uint(front) || rim)) return true;
        return false;
    }
    [mutating]
    bool count(uint id, uint prim, bool front, bool tied) {
        if (!tied) n = 0;
        if (n == 3) return false;
        who[n++] = uint2(id << 1 | uint(front), prim);
        return true;
    }
};

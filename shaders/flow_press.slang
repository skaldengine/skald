// Strömungsgitter, dritter Schritt: Der Druck gleicht aus, was sich staut. Dadurch rollt Rauch an Decken entlang, um
// Hindernisse herum und durch Türen.
#include "flow_types.slang"

/// Abwechselnd die Hälfte der Zellen wie auf einem Schachbrett, an Ort und Stelle und ein Stück über das Ziel hinaus.
/// pc.turn: welche Hälfte
[shader("compute")] [numthreads(4, 4, 4)]
void flow_press(uint3 id: SV_DispatchThreadID) {
    uint3 n = pc.g->n;
    uint3 c = uint3(id.x * 2 + ((id.y + id.z + pc.turn) & 1), id.y, id.z);
    if (any(c + 1 >= n)) return;
    float* press = pc.g->press;
    uint row = n.x, slice = n.x * n.y, i = (c.z * n.y + c.y) * n.x + c.x;
    uint open = pc.g->walls[i] >> 8 & OPEN_ALL;
    float sum = 0, count = 0;
    // Draußen ist der Druck null, und dorthin ist es offen
    if ((open & OPEN_W) != 0) {
        count++;
        if (c.x > 0) sum += press[i - 1];
    }
    if ((open & OPEN_E) != 0) {
        count++;
        sum += press[i + 1];
    }
    if ((open & OPEN_D) != 0) {
        count++;
        if (c.y > 0) sum += press[i - row];
    }
    if ((open & OPEN_U) != 0) {
        count++;
        sum += press[i + row];
    }
    if ((open & OPEN_N) != 0) {
        count++;
        if (c.z > 0) sum += press[i - slice];
    }
    if ((open & OPEN_S) != 0) {
        count++;
        sum += press[i + slice];
    }
    press[i] = count > 0 ? lerp(press[i], (sum - press[slice * n.z + i]) / count, 1.6) : 0;
}

/// Druck abziehen. a: Luft, b: Luft neu, in w der Druck fürs nächste Mal
[shader("compute")] [numthreads(4, 4, 4)]
void flow_settle(uint3 id: SV_DispatchThreadID) {
    uint3 n = pc.g->n;
    if (any(id >= n)) return;
    float* press = pc.g->press;
    uint row = n.x, slice = n.x * n.y, i = (id.z * n.y + id.y) * n.x + id.x;
    uint wall = pc.g->walls[i] & 7;
    float3 v = T3[pc.a].Load(int4(int3(id), 0)).xyz;
    float p = press[i];
    v.x = (wall & 1) != 0 ? 0 : v.x - p + (id.x > 0 ? press[i - 1] : 0);
    v.y = (wall & 2) != 0 ? 0 : v.y - p + (id.y > 0 ? press[i - row] : 0);
    v.z = (wall & 4) != 0 ? 0 : v.z - p + (id.z > 0 ? press[i - slice] : 0);
    if (!all(isfinite(v)) || !isfinite(p)) {
        v = 0;
        p = 0;
    }
    RW3[pc.b][id] = float4(clamp(v, -60, 60), p);
}

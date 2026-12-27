#pragma once

struct Seen {
    float3 color;
    float far;
    float2 streak;
}
interface IMoving {
    Seen look(float2 at);
}
float disc(float d, float v) {
    float t = saturate((d - .95 * v) / (.1 * v + .5));
    return 1 - t * t * (3 - 2 * t);
}
float before(float a, float b) { return saturate(1 - (a - b) / (.02 * min(a, b) + .05)); }

float3 blurred<T: IMoving>(T scene, float2 px, Seen me, float2 most, uint count, float offset) {
    float mine = length(me.streak);
    bool one = mine < 1 || length(me.streak - most) < 1;
    uint tries = one ? count : count / 2;
    float3 over = 0, own = 0;
    float share = 0;
    for (uint i = 0; i < count; i++) {
        bool along = !one && (i & 1) != 0;
        float t = (float(one ? i : i / 2) + offset) / float(tries) * 2 - 1;
        float2 way = (along ? me.streak : most) * t;
        float d = length(way);
        Seen s = scene.look(px + way);
        float seen = max(before(s.far, me.far) * disc(d, length(s.streak)), before(me.far, s.far) * disc(d, mine));
        if (along)
            own += lerp(me.color, s.color, seen);
        else {
            over += s.color * seen;
            share += seen;
        }
    }
    float3 rest = one ? me.color : own / float(tries);
    return (over + (float(tries) - share) * rest) / float(tries);
}

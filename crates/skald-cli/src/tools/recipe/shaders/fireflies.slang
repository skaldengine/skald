// Fireflies: thousands of particles the graphics card moves by itself. They follow a place and flee from another.
//
// In a scene. Two rows: place and age, then speed and phase:
//     [[compute]]
//     name = "fireflies"
//     shader = "fireflies"
//     size = [2000, 2]
//     specks = 2000
//     values = { home = [0, 1.5, 0], room = 6 }
//
// In a script:
//     world:compute("fireflies", { home = hero.pos + v3(0, 1.5, 0) })
//     world:compute("fireflies", { danger = v3(0, 1, 0), fear = 4 })   -- fear = 0: nothing to flee from

struct Values {
    float3 home; // they gather around this place
    float room = 6; // how far from it they fly, in metres
    float3 danger; // they flee from here
    float fear; // up to this distance, in metres
    float3 color = float3(6, 9, 1.2); // colour of their light
    float size = .012; // half their width, in metres
}

// A slow wind that never repeats
float3 drift(float3 p, float t) {
    p = p * .35 + float3(0, t * .05, 0);
    return float3(noise(p), noise(p + 31), noise(p + 67)) * 2 - 1;
}

float4 cell(Cell c, Values v) {
    // The cells of a column belong together. All are computed at once, so each sees both as they were
    float4 a = c.near(0, -c.id.y), b = c.near(0, 1 - c.id.y);
    float3 pos = a.xyz, vel = b.xyz;
    if (c.first) {
        float3 r = float3(random(float3(c.id.x, 1, 0)), random(float3(c.id.x, 2, 0)), random(float3(c.id.x, 3, 0)));
        pos = v.home + (r * 2 - 1) * v.room * float3(1, .3, 1);
        return c.id.y == 0 ? float4(pos, 0) : float4(0, 0, 0, r.x);
    }
    float3 to = v.home - pos;
    float3 push = drift(pos, c.time) * 1.6 + to * smoothstep(.5, 1, length(to) / v.room) * .8;
    push.y += (to.y - vel.y) * .3;
    float3 away = pos - v.danger;
    float near = v.fear > 0 ? saturate(1 - length(away) / v.fear) : 0;
    push += normalize(away + 1e-4) * near * 25;
    vel = (vel + push * c.dt) * exp(-c.dt * .8);
    pos += vel * c.dt;
    return c.id.y == 0 ? float4(pos, near) : float4(vel, b.w);
}

void speck(inout Speck s, Values v) {
    float4 a = s.row(0), b = s.row(1);
    float pulse = pow(saturate(sin(s.time * lerp(.6, 1.4, s.random) + b.w * 6.28)), 3);
    s.pos = a.xyz;
    s.size = v.size * lerp(.7, 1.4, s.random);
    s.trail = b.xyz * .03;
    s.color.rgb = v.color * max(pulse, a.w);
}

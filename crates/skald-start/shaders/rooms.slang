// Rooms: parallax behind windows. A flat wall shows floors with rooms, walls and lamps in them, without a single model.
//
// materials.toml, for a wall that stands upright:
//     [tower]
//     a = { tint = [0.3, 0.29, 0.27] }
//     shader = "rooms"
// In a script, when it gets dark:
//     world:shade("tower", { lit = 0.7 })
struct Values {
    float2 size = float2(2.4, 2.8); // of a room, in metres
    float depth = 3; // of a room, in metres, 0.5 to 10
    float frame = .28; // width of the wall between the windows, in metres, 0.02 to 1
    float lit = .5; // how many rooms have light, 0 to 1
    float3 lamp = float3(5, 3.4, 1.7); // colour of their light
    float3 walls = float3(.55, .5, .44); // colour of the walls inside
    float glass = .3; // how much the panes mirror, 0 to 1
}

void surface(inout Surface s, Point p, Values v) {
    float3 n = normalize(p.rest);
    if (abs(n.y) > .7) return; // a roof has no windows
    // Along the wall, up, and into it, in metres of the model
    float3 along = normalize(cross(float3(0, 1, 0), n));
    float2 size = max(v.size, .1), q = float2(dot(p.local, along), p.local.y) / size;
    float2 id = floor(q), at = q - id;
    float2 rim = min(at, 1 - at) * size - v.frame * .5;
    float px = p.pixel() / max(p.size, 1e-4), pane = smoothstep(0, max(px, .01), min(rim.x, rim.y));
    // A thin cross in the middle of each window
    float bar = min(abs(at.x - .5) * size.x, abs(at.y - .62) * size.y);
    pane *= smoothstep(.02, .02 + max(px, .004), bar);
    if (pane <= 0) return;

    // From the pane into the box: which of its walls does the look reach first?
    float3 to = mul(transpose(p.turn), -p.view);
    float3 way = float3(dot(to, along), to.y, max(-dot(to, n), .02));
    float2 pos = at * size, goal = float2(way.x > 0 ? size.x : 0.0, way.y > 0 ? size.y : 0.0);
    float tx = (goal.x - pos.x) / (abs(way.x) < 1e-4 ? 1e-4 : way.x);
    float ty = (goal.y - pos.y) / (abs(way.y) < 1e-4 ? 1e-4 : way.y);
    float tz = v.depth / way.z, t = min(tz, min(abs(tx), abs(ty)));
    float3 hit = float3(pos, 0) + way * t;

    float3 dice = float3(random(float3(id, 1)), random(float3(id, 2)), random(float3(id, 3)));
    float3 c = v.walls * (.7 + .5 * dice);
    if (t == abs(ty)) c *= way.y > 0 ? 1.3 : .45; // ceiling and floor
    // A cupboard, a door or a picture at the back wall
    if (t == tz) {
        float2 b = abs(hit.xy / size - float2(.25 + dice.x * .5, .1 + dice.y * .35)) - float2(.12 + dice.z * .1, .3);
        c *= lerp(.35, 1, smoothstep(-.01, .01, max(b.x, b.y)));
    }
    // A lamp under the ceiling, brighter close to it
    float3 lamp = float3(size.x * .5, size.y * .92, v.depth * .5) - hit;
    float light = 1 / (.6 + dot(lamp, lamp) * .5);
    float on = step(dice.y * .999, v.lit) * (.5 + dice.x);
    float curtain = step(.75, dice.z) * step(.5, frac(at.x * 2 + .25)) * .8; // some have one
    float3 inside = c * light * (1 - curtain) + v.walls * curtain * .25;

    s.glow = inside * v.lamp * on * pane;
    s.color = lerp(s.color, inside * .12 * (1 - v.glass), pane);
    s.normal = normalize(lerp(s.normal, p.normal, pane));
    s.rough = lerp(s.rough, .04, pane);
    s.metal = lerp(s.metal, v.glass * .6, pane);
}

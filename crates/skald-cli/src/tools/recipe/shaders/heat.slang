// Heat: the air above a fire, an engine or a hot road flickers. Over the whole picture, before it is developed.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "heat"
//     at = "before"
//     values = { place = [0, 1.5, 0], reach = 2 }
// In a script, to follow something:
//     world:screen("heat", { place = car.pos + UP })
// For many small sources take particles with `haze` instead: skald docs effects
struct Values {
    float3 place; // middle of the hot air, in the world
    float reach = 3; // how far it goes from there, in metres
    float bend = 1; // how much it bends
    float fine = 4; // waves per metre
}

float3 screen(Pixel p, Values v) {
    // Where this look comes closest to the hot place, at most as far as it goes
    float along = clamp(dot(v.place - p.eye, p.view), 0, p.distance);
    float3 air = p.eye + p.view * along;
    float hot = smoothstep(1, 0, distance(air, v.place) / max(v.reach, .01));
    if (hot <= 0) return p.color;
    float3 q = air * v.fine - float3(0, p.time * 5, 0);
    float2 push = float2(noise(q), noise(q + 31)) - .5;
    float2 at = p.uv + push * hot * v.bend * .05 / max(along, 1);
    // What stands before the hot air must not be smeared into it
    return p.distance_at(at) < along ? p.color : p.at(at);
}

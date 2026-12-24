// Jelly: a thing wobbles after a push and comes to rest. For slime, a bouncing ball, a heart, a tent that was hit.
//
// materials.toml, its origin is where it stands on the ground:
//     [slime]
//     a = { tint = [0.2, 0.7, 0.3], rough = 0.15 }
//     reach = 0.5
//     shader = "jelly"
// In a script, when something hits it. The direction is as long as the push is strong:
//     slime:shade{ push = v3(0.4, 0, 0), when = time.now }
struct Values {
    float3 push; // direction and strength of the last push, in metres
    float when = -99; // time.now when it came
    float rate = 2.6; // how fast it wobbles, per second, 0.5 to 10
    float calm = 2.2; // how fast it comes to rest, 0.2 to 10
    float height = 1; // of the thing, in metres of the model, 0.05 to 20
    float alive = .02; // it never stands quite still, in metres, 0 to 0.3
}

float3 move(Point p, Values v) {
    float age = p.time - v.when, high = max(p.local.y / max(v.height, .01), 0);
    float3 from = p.world - p.at;
    float3 d = 0;
    if (age >= 0 && age < 8 / max(v.calm, .1)) {
        // The upper end swings furthest and a little later. What it loses in height it gains in width
        float swing = sin(max(age - high * .05, 0) * v.rate * 6.283) * exp(-age * v.calm);
        d = v.push * swing * high * high;
        float press = length(v.push) * cos(age * v.rate * 6.283) * exp(-age * v.calm) * .25;
        d += float3(from.x, -from.y, from.z) * press;
    }
    float t = p.time * 1.7 + p.seed * 9;
    d += float3(sin(t), 0, cos(t * .8)) * v.alive * high;
    d.y += sin(t * 1.3) * v.alive * .5 * high;
    return d;
}

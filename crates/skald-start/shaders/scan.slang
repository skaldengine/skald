// Scan: a ring of light runs over the ground and all walls, and shows shapes behind it as lines. A sonar, a pulse.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "scan"
//     at = "before"
// In a script, each time the hero sends one out:
//     world:screen("scan", { from = hero.pos, sent = time.now })
struct Values {
    float3 from; // where it begins, in the world
    float sent = -99; // time.now when it was sent
    float speed = 14; // in metres per second, 1 to 100
    float far = 45; // so far it runs, in metres, 1 to 300
    float3 color = float3(.3, 1.6, 2.6); // colour of the light
    float width = 2.5; // of what it leaves behind, in metres, 0.2 to 20
    float rows = 2; // lines per metre in it, 0 to 8
    float3 marked = float3(3, .5, .15); // colour of what has a mark, seen for a while longer
}

float3 screen(Pixel p, Values v) {
    float age = p.time - v.sent, front = age * v.speed;
    float last = v.far / max(v.speed, .1);
    if (age < 0 || age > last + 3 || p.sky) return p.color;
    float r = distance(p.world, v.from), behind = front - r;
    if (behind < 0 || r > v.far) return p.color;
    float fade = saturate(1 - r / v.far);

    float ring = exp(-behind * 7) * 2 + exp(-behind / max(v.width, .01)) * .35;
    // Lines of equal height, no finer than a few pixels
    float3 n = p.normal_at(p.uv);
    float px = p.distance / p.size.y * 1.2 * v.rows / max(length(n.xz) + .15, .15);
    float line_at = abs(frac(p.world.y * v.rows + .5) - .5);
    float drawn = smoothstep(.06 + px, 0, line_at) * saturate(1.3 - px * 3) * saturate(length(n.xz) * 3);
    float3 light = v.color * (ring + drawn * exp(-behind / max(v.width * 2, .01)));
    if (p.mark_at(p.uv) > 0) light = v.marked * (.25 + saturate(dot(n, -p.view)) * .5) * exp(-behind / v.speed / 1.5);
    return p.color + light * fade * p.white;
}

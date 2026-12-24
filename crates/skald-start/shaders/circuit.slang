// Circuit: paths of light run over plates of dark metal, pulses travel along them. For a machine, a ship, a tomb of old ones.
//
// materials.toml:
//     [core]
//     a = { tint = [0.06, 0.065, 0.075], rough = 0.35 }
//     shader = "circuit"
// In a script, to wake it up:
//     go(function() tween(3, function(k) core:shade{ power = k } end) end)
struct Values {
    float3 light = float3(.4, 3, 5); // colour of the paths
    float power = 1; // 0 is dead, 0 to 4
    float size = .14; // of a piece of path, in metres, 0.01 to 2
    float width = .1; // of a path, in parts of a piece, 0.02 to 0.4
    float speed = 1.5; // of the pulses, in pieces per second, 0 to 10
    float dense = .75; // how many pieces have a path, 0 to 1
}

/// Metres across the face
float2 on_face(Point p) {
    float3 a = abs(p.rest);
    return a.y > max(a.x, a.z) ? p.local.xz : a.x > a.z ? p.local.zy : p.local.xy;
}

void surface(inout Surface s, Point p, Values v) {
    float size = max(v.size, 1e-3);
    float2 q = on_face(p) / size, id = floor(q), at = frac(q) - .5;
    float r = random(float3(id, 1)), px = p.pixel() / size / max(p.size, 1e-4);
    // Each piece turns its corner one way or the other. Together they make long, winding paths
    if (r < .5) at.x = -at.x;
    float2 c = at.x + at.y > 0 ? float2(.5, .5) : float2(-.5, -.5);
    float2 d = abs(at - c);
    // An angle of forty-five degrees instead of a round corner looks like a drawn circuit
    float way = abs(max(max(d.x, d.y), (d.x + d.y) * .75) - .5);
    float drawn = smoothstep(v.width * .5 + px, v.width * .5 - px, way) * step(random(float3(id, 2)), v.dense);
    float around = exp(-way * 9) * step(random(float3(id, 2)), v.dense) * .15;
    // A contact here and there
    float dot_at = smoothstep(.17 + px, .17 - px, length(frac(q) - .5)) * step(.93, random(float3(id, 3)));
    drawn = max(drawn, dot_at);

    float wave = noise(float3(id * .23, p.time * v.speed * .35)) * 3 + dot(id, float2(.13, .21)) - p.time * v.speed * .4;
    float pulse = pow(frac(wave), 6) * 3 + .25;
    float far = saturate(px * 3);
    float light = lerp((drawn + around) * pulse, v.width * 1.2, far) * v.power;
    s.glow = v.light * light;
    // The paths lie in a groove
    s.color *= 1 - drawn * .7 * (1 - far);
    s.ao *= 1 - smoothstep(v.width * 1.4, v.width * .5, way) * .4 * (1 - far);
}

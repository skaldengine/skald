// Shield: a dome that is almost invisible until something hits it. Then a wave runs out from there.
//
// materials.toml:
//     [shield]
//     veil = { opacity = 0.4, soft = 0.3, edge = 1 }
//     emissive = [0.3, 1.2, 3]
//     shader = "shield"
// In a script. A hit is its place and its moment, the shield remembers the last three:
//     local n = 0
//     local function struck(pos)
//         n = n % 3 + 1
//         dome:shade{ ["hit" .. n] = { pos.x, pos.y, pos.z, time.now } }
//     end
struct Values {
    float4 hit1 = float4(0, 0, 0, -9); // x, y, z in the world, and time.now when it was struck
    float4 hit2 = float4(0, 0, 0, -9);
    float4 hit3 = float4(0, 0, 0, -9);
    float3 light = float3(.8, 3, 7);
    float on = 1; // 0 is down
    float mesh = 3; // facets per metre
    float speed = 3; // of the wave, in metres per second
}

float wave(Point p, float4 hit, float speed) {
    float age = p.time - hit.w;
    if (age < 0 || age > 1.2) return 0;
    float r = distance(p.world, hit.xyz), front = r - age * speed;
    float fade = 1 - age / 1.2;
    return (exp(-front * front * 30) + exp(-r * 5) * fade) * fade;
}

void surface(inout Surface s, Point p, Values v) {
    float2 c = cells(p.local * p.size * v.mesh);
    // From afar a seam is thinner than a pixel and would only flicker, there it gives way to its mean
    float seam = lerp(smoothstep(.12, 0, c.y - c.x), .2, saturate(p.pixel() * v.mesh * 3));
    float struck = wave(p, v.hit1, v.speed) + wave(p, v.hit2, v.speed) + wave(p, v.hit3, v.speed);
    s.opacity = saturate(.03 + edge(p, 3) * .5 + seam * .08 + struck * (.3 + seam)) * v.on;
    s.glow = v.light * (.3 + edge(p, 3) + struck * 2);
}

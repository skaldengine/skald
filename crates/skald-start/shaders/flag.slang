// Flag: cloth in the wind, held at one side. Waves run along it, wider and wider towards the free end.
//
// materials.toml, for a flat piece of cloth with UVs and enough points:
//     [banner]
//     a = { set = "cloth", size = 1 }
//     two_sided = true
//     reach = 0.6
//     shader = "flag"
// In a script, as strong as the wind of the moment:
//     world:shade("banner", { wind = 0.3 + math.sin(time.now * 0.3) * 0.2 })
struct Values {
    float wind = .5; // 0 is calm, 0 to 1.5
    float waves = 1.6; // waves along the cloth, 0.3 to 8
    float speed = 1.4; // waves per second, 0 to 5
    float sag = .15; // how far it hangs down without wind, in metres, 0 to 2
    bool top = false; // held at its upper edge like a banner, not at the side with u = 0
}

float3 move(Point p, Values v) {
    // 0 where it is held, 1 at the free end
    float free = saturate(v.top ? p.uv.y : p.uv.x), beside = v.top ? p.uv.x : p.uv.y;
    float t = p.time * v.speed + p.seed * 7;
    float way = (free * v.waves - t) * 6.283;
    float wave = sin(way + beside * 1.3) + .45 * sin(way * 1.7 + beside * 3 + 2) + .25 * sin(way * .6 - beside * 2);
    float3 side = normalize(p.normal);
    float3 d = side * wave * free * v.wind * .22;
    // Without wind it hangs. The stronger the wind, the more it flies
    d.y -= free * free * v.sag * saturate(1 - v.wind);
    d += side * free * free * v.wind * .15;
    return d;
}

// X-ray: walls open where they stand between the camera and somebody. Shadows and reflections keep the whole wall.
//
// materials.toml, for everything that may open:
//     [wall]
//     a = { set = "brick", size = 1.6 }
//     shader = "xray"
// In a script, in tick(dt):
//     world:shade("wall", { who = hero.pos + UP, radius = 1.4 })      -- radius = 0 closes it again
struct Values {
    float3 who; // who must be seen, in the world
    float radius = 0; // of the opening, in metres
    float3 rim = float3(.3, 1.5, 2.5); // light of its edge
    float grain = 5; // how torn the edge is, waves per metre
}

// Distance to the edge of the opening, below 0 it is open
float open(Point p, Values v) {
    if (p.ray || v.radius <= 0) return 9;
    float3 way = v.who - p.eye, here = p.world - p.eye;
    float along = dot(here, way) / max(dot(way, way), .0001);
    // What stands behind them stays, and so does the floor under their feet
    if (along <= 0 || along > .96) return 9;
    return length(here - way * along) - v.radius * (.8 + .4 * noise(p.world * v.grain));
}

bool hole(Point p, Values v) { return open(p, v) < 0; }

void surface(inout Surface s, Point p, Values v) { s.glow = v.rim * exp(-max(open(p, v), 0) * 25); }

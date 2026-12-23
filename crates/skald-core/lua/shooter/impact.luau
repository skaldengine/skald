-- Was man von einem Schuss sieht und hört: Mündungsfeuer, Leuchtspur, Einschläge, Löcher, Hülsen, Explosionen.
local I = { marks = {}, most = 90, look = {} }

-- Einschlag je Oberfläche: Farbe des Staubs, Funken, Brocken, wie laut. Fehlt eine, gilt `stone`
I.look = {
    stone = { dust = { 0.62, 0.58, 0.52, 0.55 }, sparks = 4, chunks = 7 },
    brick = { dust = { 0.60, 0.42, 0.33, 0.55 }, sparks = 2, chunks = 8 },
    plaster = { dust = { 0.80, 0.78, 0.74, 0.6 }, sparks = 0, chunks = 6 },
    metal = { dust = { 0.4, 0.4, 0.42, 0.25 }, sparks = 22, chunks = 0 },
    wood = { dust = { 0.52, 0.40, 0.27, 0.45 }, sparks = 0, chunks = 9 },
    glass = { dust = { 0.85, 0.9, 0.92, 0.3 }, sparks = 3, chunks = 12 },
    earth = { dust = { 0.33, 0.27, 0.20, 0.6 }, sparks = 0, chunks = 10 },
    grass = { dust = { 0.30, 0.29, 0.18, 0.5 }, sparks = 0, chunks = 8 },
    gravel = { dust = { 0.52, 0.48, 0.42, 0.6 }, sparks = 2, chunks = 12 },
    snow = { dust = { 0.95, 0.97, 1.0, 0.7 }, sparks = 0, chunks = 6 },
    cloth = { dust = { 0.55, 0.5, 0.45, 0.35 }, sparks = 0, chunks = 0 },
    water = { dust = { 0.8, 0.88, 0.92, 0.5 }, sparks = 0, chunks = 0 },
    flesh = { dust = { 0.32, 0.03, 0.02, 0.6 }, sparks = 0, chunks = 0 },
}
-- Modelle der Löcher je Oberfläche: `impact.holes.metal = "hole_metal"`. `any` gilt für alle übrigen
I.holes = {}
local ring, nextone = {}, 1
local lamps = {}

local function side(n)
    local a = if math.abs(n.y) < 0.9 then UP else v3(1, 0, 0)
    return vector.normalize(vector.cross(a, n))
end
-- Loch als flaches Ding auf der Fläche. Das älteste zieht um
local function hole(h, size)
    local model = I.holes[h.surface] or I.holes.any
    if not model or h.zone or (h.entity and h.entity.grounded == false) then return end
    local e = ring[nextone]
    if not e or not e.alive or e.model ~= model then
        if e and e.alive then e:remove() end
        e = world:spawn({ model = model, rt = false, far = 45 })
        ring[nextone] = e
    end
    nextone = nextone % I.most + 1
    local n = h.normal
    e.pos = h.pos + n * 0.004
    e.scale = size * rand(0.8, 1.25)
    -- Die Scheibe liegt in ihren Achsen flach, y zeigt von der Wand weg
    local tilt = math.deg(math.acos(clamp(n.y, -1, 1)))
    e:rotate(math.deg(math.atan2(n.x, n.z)), tilt, 0)
    e.visible = true
end

function I.hit(h, dir, power)
    local l = I.look[h.surface] or I.look.stone
    local n, k = h.normal, clamp(power or 1, 0.3, 2.5)
    local back = vector.normalize(n * 1.2 - dir * 0.4)
    local d = l.dust
    fx:burst({
        kind = "staub", pos = h.pos + n * 0.03, count = math.ceil(4 * k), vel = back * 1.3, spread = 0.7, drag = 3.5,
        size = 0.05 * k, grow = 5, life = 0.7, color = d, wind = 0.4,
    })
    if h.surface == "flesh" then
        fx:burst({
            kind = "staub", pos = h.pos, count = 5, vel = dir * 1.6, spread = 0.9, size = 0.03, grow = 3.5, life = 0.35,
            drag = 5, color = d,
        })
        return
    end
    if l.chunks > 0 then
        fx:burst({
            kind = "brocken", pos = h.pos + n * 0.02, count = math.ceil(l.chunks * k), vel = back * 2.4, spread = 1.7,
            gravity = 9.8, size = 0.011 * math.sqrt(k), life = 0.9, color = { d[1] * 0.8, d[2] * 0.8, d[3] * 0.8, 1 },
        })
    end
    if l.sparks > 0 then
        fx:burst({
            kind = "funke", pos = h.pos + n * 0.02, count = math.ceil(l.sparks * k), vel = back * 3.4, spread = 2.8,
            gravity = 9.8, size = 0.006, life = 0.32, color = { 9, 5, 1.8, 1 }, drag = 1.2,
        })
    end
    if h.surface == "water" then
        world:ripple(h.pos, 0.25, 1)
        return
    end
    hole(h, 1)
    if h.out and (h.depth or 0) < 0.6 then
        hole({ pos = h.out, normal = -n, surface = h.surface }, 1.35)
        fx:burst({
            kind = "staub", pos = h.out, count = 3, vel = dir * 1.6, spread = 0.6, drag = 3, size = 0.05, grow = 4,
            life = 0.5, color = d,
        })
    end
end
-- Klang eines Einschlags in der Nähe und das Zischen daran vorbei
function I.sound(h, dir, w)
    if h.zone then return end
    if dist(cam.pos, h.pos) < 40 then
        audio:hit(if w.sound.hit ~= "" then w.sound.hit else "bullet", h.surface, 0.6, { pos = h.pos })
    end
end

-- Licht der Mündung: wenige Lampen, die reihum gehen
local function lamp()
    for _, l in lamps do
        if l.left <= 0 then return l end
    end
    if #lamps >= 6 then return lamps[1] end
    local e = world:spawn({ pos = v3() })
    e:light({ kind = "point", range = 11, power = 0, color = { 1, 0.66, 0.34 }, shadow = false })
    local l = { e = e, left = 0 }
    table.insert(lamps, l)
    return l
end
function I.light(pos, power, secs)
    local l = lamp()
    l.e.pos = pos
    l.power, l.left, l.secs = power, secs, secs
    l.e.power = power
end
function I.flash(at, dir, f, own)
    if f.size > 0 then
        fx:burst({
            kind = "flamme", pos = at + dir * 0.05, count = math.ceil(4 * f.size), vel = dir * 3.5, spread = 0.7,
            size = 0.045 * f.size, grow = 0.4, life = 0.045, color = { 14, 8, 3.4, 1 }, drag = 2,
        })
        fx:burst({
            kind = "funke", pos = at, count = math.ceil(3 * f.size), vel = dir * 9, spread = 3, size = 0.004,
            life = 0.09,            color = { 12, 6, 2, 1 }, drag = 3,
        })
    end
    if f.smoke > 0 then
        fx:burst({
            kind = "staub", pos = at + dir * 0.1, count = math.ceil(2 * f.smoke), vel = dir * 1.4 + UP * 0.25,
            spread = 0.25, size = if own then 0.025 else 0.05, grow = 6, life = 0.8, drag = 2.4,
            color = { 0.62, 0.62, 0.64, if own then 0.10 else 0.2 }, wind = 0.6,
        })
    end
    if f.light > 0 then I.light(at + dir * 0.2, 260 * f.light, 0.06) end
end
function I.shell(at, right, f)
    if f.shells <= 0 then return end
    fx:burst({
        kind = "brocken", pos = at, count = math.ceil(f.shells), vel = right * 2.2 + UP * 1.5, spread = 0.35,
        gravity = 9.8, size = 0.009, life = 1.6, color = { 0.85, 0.55, 0.2, 1 }, drag = 0.2,
    })
end

function I.blast(pos, b)
    local r = b.radius
    I.light(pos + UP * 0.6, 9000, 0.35)
    fx:burst({
        kind = "flamme", pos = pos + UP * 0.3, count = 34, vel = UP * 2.2, spread = r * 1.5, size = r * 0.12,
        grow = 2.2,        life = 0.38, color = { 13, 6, 2, 1 }, drag = 4,
    })
    fx:burst({
        kind = "staub", pos = pos + UP * 0.3, count = 46, vel = UP * 1.6, spread = r * 1.1, size = r * 0.14, grow = 4.5,
        life = 2.6, color = { 0.24, 0.22, 0.20, 0.75 }, drag = 2.2, wind = 0.6,
    })
    fx:burst({
        kind = "brocken", pos = pos + UP * 0.1, count = 60, vel = UP * 5, spread = r * 1.7, gravity = 9.8, size = 0.025,
        life = 2, color = { 0.24, 0.21, 0.18, 1 }, drag = 0.3,
    })
    fx:burst({
        kind = "funke", pos = pos + UP * 0.2, count = 70, vel = UP * 4, spread = r * 3, gravity = 9.8, size = 0.011,
        life = 0.9, color = { 10, 5, 1.6, 1 }, drag = 0.8,
    })
    local d = dist(cam.pos, pos)
    cam:shake(clamp(0.9 * (1 - d / (r * 6)), 0, 0.9))
    audio:play("blast", { pos = pos, vol = 1 })
end
function I.step(dt)
    for _, l in lamps do
        if l.left > 0 then
            l.left -= dt
            l.e.power = l.power * clamp(l.left / l.secs, 0, 1) ^ 2
        end
    end
end
function I.clear()
    for _, e in ring do
        if e.alive then e:remove() end
    end
    ring, nextone = {}, 1
end

return I

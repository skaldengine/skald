-- Was man von einem Schuss sieht und hört: Mündungsfeuer, Leuchtspur, Einschläge, Löcher, Hülsen, Explosionen.
-- `own`: Größe des eigenen Mündungsfeuers in der Ich-Ansicht, sonst verdeckt es das Ziel
-- `blood`: Faktor auf die Farbe des Bluts
local I = { most = 90, own = 0.55, blood = { 0.5, 0.45, 0.45, 1 }, stay = 240 }

-- Löcher je Oberfläche, `any` gilt für alle übrigen: `impact.holes.metal = { decal = "hole_metal", size = 0.04 }` ist
-- ein Aufkleber mit diesem Werkstoff, ein Name allein ein flaches Modell. Dazu `cells`, `depth`, `life`
I.holes = {}
-- Blut an dem, den es trifft, und an der Wand hinter ihm. Dieselben Angaben, ohne sie bleibt nichts zurück
I.wound, I.splash = nil, nil
local ring, nextone = {}, 1
local stuck, nextmark = {}, 1

-- Aufkleber werfen. Was sich bewegt, nimmt ihn mit
local function stick(m, h, dir, size)
    local k, e = (m.size or 0.07) * size * rand(0.8, 1.25), h.entity
    local on = if h.zone or e and e.alive and e.mass > 0 then e else nil
    local id = fx:decal({
        material = m.decal, pos = h.pos, dir = dir, spin = rand(0, 360), size = v3(k, k, m.depth or 0.06), on = on,
        cell = math.floor(rand(0, 1000)) % (m.cells or 1), life = m.life or (if h.zone then 12 else 0), fade = 3,
    })
    if on then return end
    -- Der älteste geht
    if stuck[nextmark] then fx:fade_decal(stuck[nextmark], 2) end
    stuck[nextmark] = id
    nextmark = nextmark % I.stay + 1
end

-- Loch als flaches Ding auf der Fläche. Das älteste zieht um
local function hole(h, size)
    local model = I.holes[h.surface] or I.holes.any
    if not model or h.old or h.zone then return end
    if type(model) == "table" then
        -- Was zerbrochen ist, liegt gleich woanders
        local e = h.entity
        if not e or e.alive and not e.broken then stick(model, h, -h.normal, size) end
        return
    end
    if h.entity and h.entity.grounded == false then return end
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

-- Einschlag: `h` = { pos, normal, surface, zone, out, depth } wie aus `world:shoot`. Die Effekte sind die der
-- Bibliothek, `bullet` je Oberfläche und `blood`. Eine Datei gleichen Namens in effects/ ersetzt sie
function I.hit(h, dir, power)
    local k = math.sqrt(clamp(power or 1, 0.3, 4))
    if h.zone or h.surface == "flesh" then
        fx:play("blood", { pos = h.pos, normal = -dir + UP * 0.3, scale = 0.55 * k, color = I.blood })
        if h.old then return end
        if I.wound and h.zone and h.entity and h.entity.alive then stick(I.wound, h, dir, k) end
        local wall = I.splash and world:ray(h.pos + dir * 0.25, dir + UP * rand(-0.3, 0.1), 2.4)
        if wall then stick(I.splash, wall, dir, k) end
        return
    end
    -- Was wegfliegt, geht zwischen der Fläche und dem Weg zurück
    local back = vector.normalize(h.normal * 1.4 - dir * 0.4)
    fx:play("bullet", { pos = h.pos + h.normal * 0.01, normal = back, on = h.surface, scale = k })
    if h.surface == "water" then
        world:ripple(h.pos, 0.25, 1)
        return
    end
    hole(h, 1)
    if h.out and (h.depth or 0) < 0.6 then
        hole({ pos = h.out, normal = -h.normal, surface = h.surface, old = h.old, entity = h.entity }, 1.35)
        fx:play("bullet", { pos = h.out, normal = dir, on = h.surface, scale = k * 0.7 })
    end
end
-- Klang eines Einschlags in der Nähe
function I.sound(h, w)
    if dist(cam.pos, h.pos) < 40 then
        audio:hit(w.sound.impact, if h.zone then "flesh" else h.surface, 0.6, { pos = h.pos })
    end
end

-- Das Licht hängt nicht daran, wie groß man das eigene Feuer sieht: Den Raum erhellt es so wie jedes andere
function I.flash(at, dir, f, own)
    if f.size > 0 then
        fx:play(if f.size > 1.3 then "muzzle_heavy" else "muzzle_flash", {
            pos = at,
            normal = dir,
            scale = f.size * (if own then I.own else 1),
            light = (f.light or 1) / (if own then I.own else 1),
        })
    end
end
-- Was nach dem letzten Schuss aus dem Lauf kringelt. Der Effekt läuft, bis er angehalten wird. `l` merkt ihn sich
function I.smoke(l, size)
    if l.curl and l.curl.id then fx:stop(l.curl.id) end
    l.curl = if size > 0 then { wait = 0.12, left = 0.9, size = size * 0.7 } else nil
end
function I.curl(l, dt, at, dir)
    local c = l.curl
    c.wait -= dt
    if c.wait > 0 then return end
    if c.id then fx:move(c.id, at) else c.id = fx:play("muzzle_smoke", { pos = at, normal = dir, scale = c.size }) end
    c.left -= dt
    fx:rate(c.id, clamp(c.left / 0.6, 0, 1))
    if c.left <= 0 then I.smoke(l, 0) end
end
function I.shell(at, right, f, vel)
    if f.shells <= 0 then return end
    -- Die Hülse verlässt die Waffe entlang x
    local yaw = math.deg(math.atan2(-right.z, right.x))
    fx:play(f.shell or "casing", { pos = at, rot = v3(yaw, 0, 0), vel = vel, scale = f.shells })
end

function I.blast(pos, b)
    local r = b.radius
    fx:play(b.effect or (if r < 8 then "grenade" else "explosion"), { pos = pos, scale = r / 5 })
    -- Jedes Bild eines geteilten Bildschirms wackelt so, wie nah es daran ist
    for n = 1, cam.views do
        local c = cam:view(n)
        c:shake(clamp(0.9 * (1 - dist(c.pos, pos) / (r * 6)), 0, 0.9))
    end
    if b.sound ~= "" then audio:play(b.sound or "blast", { pos = pos, vol = 1 }) end
end
function I.clear()
    for _, e in ring do
        if e.alive then e:remove() end
    end
    ring, nextone = {}, 1
    for _, id in stuck do
        fx:fade_decal(id, 0.1)
    end
    stuck, nextmark = {}, 1
end

return I

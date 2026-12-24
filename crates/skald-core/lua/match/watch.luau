-- Zusehen: durch die Augen eines Spielers, über seine Schulter, mit freier Kamera und von oben. Dieselbe Kamera für
-- den, der ausgeschieden ist (`skald/match/replay`), und für jemanden, der gar nicht mitspielt: Er steht in
-- `game.viewer` = { who, way, label, sub }. Beschreibung in docs/en/matches.md#watching-a-match
local arms = require("skald/arms")
local keys = require("skald/shooter/keys")
local shooter = require("skald/shooter")
local W = {
    -- Der Reihe nach, die erste zuerst
    ways = { "eyes", "shoulder", "free", "top" },
    -- Für Ausgeschiedene, wo Gegner nicht verborgen sind: Eine freie Kamera sähe mehr als ihre Leute
    close = { "eyes", "shoulder" },
    words = { eyes = "their eyes", shoulder = "from behind", free = "free camera", top = "from above" },
    -- Sehwinkel, Meter je Sekunde der freien Kamera, Höhe von oben, Sekunden bei einem Gefallenen
    fov = 58, speed = 9, height = 24, stay = 1.2,
}

-- Durch wessen Augen `v` sieht, dessen Figur fehlt in diesem Bild
function W.hide(v, cam, on)
    if v.last == on then return end
    if v.last and v.last.alive then cam:hide(v.last, false) end
    v.last = on
    if on then cam:hide(on, true) end
end
-- Wieder von vorn, nur die gewählte Ansicht bleibt
function W.reset(v)
    v.who, v.lost, v.pos, v.vel, v.mid, v.label, v.sub = nil, nil, nil, nil, nil, nil, nil
end

local function lens(zoom) return math.deg(2 * math.atan(math.tan(math.rad(W.fov / 2)) / zoom)) end
local function zoom(s)
    local w = arms.now(s.arms)
    return if w then lerp(1, w.aim.zoom, smooth(s.arms.aim)) else 1
end
-- So weit zurück, wie Platz ist
local function back(from, way, own)
    local far = vector.magnitude(way)
    local h = world:ray(from, way, far + 0.3, own)
    return from + way * (if h then math.max(0.4, h.dist - 0.25) / far else 1)
end
local function put(cam, pos, dir, fov)
    cam.pos, cam.target, cam.roll, cam.fov = pos, pos + dir * 5, 0, fov
    cam.see_through, cam.aperture = 0, 0
end
local function behind(s)
    local dir = s:aim()
    local seat = s.ride and s.ride.d.view
    local way = dir * -(if seat then seat[1] else 2.6) + s.e.right * 0.45 + UP * (if seat then seat[3] else 0.2)
    return back(s:eye(), way, s.ride and s.ride.e), dir
end
local function free(v, cam, i, dt)
    if not v.pos then
        local dir = vector.normalize(cam.target - cam.pos)
        v.pos, v.vel, v.yaw = cam.pos, v3(), yaw_to(v3(), dir)
        v.pitch = math.deg(math.asin(clamp(dir.y, -1, 1)))
    end
    v.yaw, v.pitch = (v.yaw - i.look_x) % 360, clamp(v.pitch - i.look_y, -88, 88)
    local dir = shooter.ahead(v.yaw, v.pitch)
    local up = (if keys.down(i, "jump") then 1 else 0) - (if keys.down(i, "crouch") then 1 else 0)
    local way = dir * i.y + dir_of(v.yaw - 90) * i.x + UP * up
    v.vel = damp(v.vel, way * (W.speed * (if keys.down(i, "run") then 3 else 1)), 8, dt)
    v.pos += v.vel * dt
    put(cam, v.pos, dir, W.fov)
end
-- Von oben, ein wenig schräg. Gehen verschiebt das Bild, Rad oder Springen und Ducken ändern die Höhe
local function above(v, q, cam, i, dt)
    if not v.mid then
        v.mid, v.off = if q then q.e.pos else cam.pos, v3()
        v.yaw = v.yaw or yaw_to(cam.pos, cam.target)
    end
    local lift = (if keys.down(i, "jump") then 1 else 0) - (if keys.down(i, "crouch") then 1 else 0)
    v.tall = clamp((v.tall or W.height) * (1 + lift * dt - i.wheel * 0.1), 8, 90)
    v.yaw = (v.yaw - i.look_x) % 360
    local ahead = dir_of(v.yaw)
    v.off += (ahead * i.y + dir_of(v.yaw - 90) * i.x) * (v.tall * 0.8 * dt)
    if q then v.mid = damp(v.mid, q.e.pos, 6, dt) end
    local mid = v.mid + v.off
    local pos = mid + UP * v.tall - ahead * (v.tall * 0.3)
    put(cam, pos, vector.normalize(mid - pos), W.fov)
    -- Dächer und Decken lösen sich auf
    cam.see_through = v.tall * 0.8
end

-- Ein Bild weiter. v: Stand dessen, der zusieht, all: wem er zusehen darf, cam und i: sein Bild und sein Gerät,
-- ways: welche Ansichten. Gibt zurück, bei wem er ist
function W.step(v, all, cam, i, dt, ways)
    local q = v.who
    -- Wer gerade fiel, bleibt noch kurz im Bild
    if q and not table.find(all, q) then
        v.lost = (v.lost or 0) + dt
        if v.lost > W.stay or not q.e.alive then q = nil end
    else
        v.lost = nil
    end
    local step = (if keys.pressed(i, "fire") then 1 else 0) - (if keys.pressed(i, "aim") then 1 else 0)
    if #all > 0 and (not q or step ~= 0) then
        local at = q and table.find(all, q) or (if step < 0 then 1 else 0)
        q = all[(at - 1 + (if step == 0 then 1 else step)) % #all + 1]
        v.pos, v.mid, v.lost = nil, nil, nil
        cam:cut()
    end
    v.who = q
    local at = table.find(ways, v.way) or 1
    if keys.pressed(i, "use") then
        at = at % #ways + 1
        v.pos, v.mid = nil, nil
        cam:cut()
    end
    v.way = ways[at]
    local way = v.way
    if not q and way ~= "top" then way = "free" end
    local own = way == "eyes" and not q.s:dead()
    W.hide(v, cam, if own then q.e else nil)
    if way == "top" then
        above(v, q, cam, i, dt)
    elseif way == "free" then
        -- Bei jemand anderem: von hinten beginnen
        if not v.pos and q then
            local pos, dir = behind(q.s)
            put(cam, pos, dir, W.fov)
        end
        free(v, cam, i, dt)
    elseif own then
        put(cam, q.s:eye(), q.s:aim(), lens(zoom(q.s)))
    else
        local pos, dir = behind(q.s)
        put(cam, pos, dir, W.fov)
    end
    v.label = if way == "free" or not q then W.words.free else q.name
    v.sub = `{ui:key(keys.name("fire"))} next   {ui:key(keys.name("use"))} {W.words[ways[at % #ways + 1]]}`
    return q
end
-- Wessen Leben und Waffe dazu gehören: nur wer selbst im Bild ist, nicht seine Umgebung
function W.shown(v)
    local q = v.who
    return if q and q.alive and q.e.alive and (v.way == "eyes" or v.way == "shoulder") then q else nil
end

-- Jemand, der nicht mitspielt ---------------------------------------------------
function W.update(g, dt)
    local v = g.viewer
    if not v then
        v = { way = "shoulder" }
        g.viewer = v
    end
    local all = {}
    for _, q in g.players do
        if q.alive and q.e.alive then table.insert(all, q) end
    end
    W.step(v, all, cam, input, dt, W.ways)
end
function W.stop(g)
    local v = g.viewer
    if not v then return end
    W.hide(v, cam, nil)
    g.viewer = nil
    cam.see_through = 0
    cam:cut()
end

return W

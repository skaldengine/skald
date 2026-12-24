-- Kamera am Auto: verfolgend, auf der Haube, im Wagen, an der Stoßstange und am Rand der Strecke. `s` ist, wer am
-- Steuer sitzt: s.cam bewegt sie, s.device dreht den Blick, s.now merkt sich, was die Kamera sich merken muss.
local shots = require("skald/drive/shots")
-- `film`: Solange eine Wiederholung läuft, stellt sie die Kamera und nicht das Spiel
local C = { film = nil, views = { "chase", "far", "bonnet", "cockpit", "bumper", "tv" } }
C.set = {
    chase = { back = 5.4, up = 1.62, look = 0.92, fov = 48, wide = 13, turn = 5.5 },
    far = { back = 8.2, up = 2.55, look = 0.8, fov = 46, wide = 11, turn = 4.2 },
}

function C.cut(s)
    s.now = {}
    s.cam:cut()
end

-- Rauschen ohne Sprünge, 1 bis etwa 12 Schwingungen in der Sekunde
local function noise(t, k)
    return math.sin(t * 7.1 + k * 1.7) * 0.5 + math.sin(t * 13.7 + k * 3.1) * 0.3 + math.sin(t * 29.3 + k * 5.3) * 0.2
end

-- Hinter dem Auto. Sie sieht dorthin, wohin es fährt, nicht wohin es zeigt: Man sieht jeden Drift
local function chase(s, car, set, dt)
    local cam, now, turned = s.cam, s.now, s.device.look_x
    local size = car.size
    local v, fast = car.vel, clamp(car.speed / 80, 0, 1)
    local flat = v3(v.x, 0, v.z)
    local f = car.forward
    local dir = vector.normalize(v3(f.x, 0, f.z))
    if vector.magnitude(flat) > 4 and vector.dot(flat, dir) > 0 then
        dir = vector.normalize(dir * 0.55 + vector.normalize(flat) * 0.45)
    end
    local yaw = yaw_to(v3(), dir)
    if not now.yaw then
        now = { yaw = yaw, look = 0, back = 0, y = car.pos.y, g = v3() }
        s.now = now
    end
    now.yaw = now.yaw + wrap(yaw - now.yaw) * (1 - math.exp(-set.turn * dt))
    -- Umsehen mit Maus oder rechtem Stick, nach einer Weile wieder nach vorn
    if turned ~= 0 then
        now.look, now.idle = clamp(now.look - turned, -170, 170), 0
    else
        now.idle = (now.idle or 0) + dt
        if now.idle > 0.8 then now.look = damp(now.look, 0, 4, dt) end
    end
    -- Beim Beschleunigen fällt sie zurück, beim Bremsen rückt sie auf
    now.g = now.g + (car.g - now.g) * (1 - math.exp(-5 * dt))
    now.back = damp(now.back, clamp(-now.g.z, -1.1, 0.8) * 0.55 + fast * 0.35, 4, dt)
    now.y = if math.abs(now.y - car.pos.y) > 2 then car.pos.y else damp(now.y, car.pos.y, 12, dt)
    local mid = v3(car.pos.x, now.y, car.pos.z)
    local back = dir_of(now.yaw + now.look) * -1
    local far = set.back * (size.z / 4.5) + now.back
    local up = set.up * (0.55 + 0.45 * size.y / 1.35)
    local pos = mid + back * far + UP * up
    -- Nichts zwischen Kamera und Auto, und nie im Boden
    local head = mid + UP * (size.y * 0.9)
    local to = pos - head
    local hit = world:ray(head + vector.normalize(to) * (size.z * 0.55), to, vector.magnitude(to))
    if hit and hit.entity ~= car.entity then
        pos = head + vector.normalize(to) * math.max(hit.dist + size.z * 0.55 - 0.25, 1.2)
    end
    local floor = world:ground(pos.x, pos.z) + 0.35
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    -- Rütteln: Straße, Tempo, Reifen am Rand
    now.shake = damp(now.shake or 0, clamp(car.kick * 0.25, 0, 0.5) + fast ^ 3 * 0.35 + car.bang, 9, dt)
    local t, a = time.now, now.shake * 0.022
    local jolt = v3(noise(t, 1), noise(t, 2) * 1.3, noise(t, 3)) * a
    cam.pos = pos + jolt * 0.4
    cam.target = mid + UP * (set.look * size.y / 1.35) - back * (3.2 + 3 * fast) + jolt
    cam.fov = set.fov + set.wide * smooth(fast)
    cam.roll = clamp(now.g.x * -0.9, -1.6, 1.6)
    cam.focus = far + size.z * 0.2
end

-- Fest am Auto, mit einem Kopf, der den Kräften etwas nachgibt
local function mounted(s, car, at, fov, head, dt)
    local cam, now, turned = s.cam, s.now, s.device.look_x
    now.g = now.g or car.g
    now.g = now.g + (car.g - now.g) * (1 - math.exp(-7 * dt))
    now.shake = damp(now.shake or 0, clamp(car.kick * 0.3, 0, 0.6) + (car.speed / 80) ^ 2 * 0.25, 12, dt)
    local g, t = now.g, time.now
    local lean = v3(-g.x * 0.045, -clamp(g.y - 1, -1, 1) * 0.02, -g.z * 0.05) * head
    local jolt = v3(noise(t, 1), noise(t, 2), 0) * now.shake * 0.006
    -- Der Blick geht ein Stück in die Kurve
    now.turn = damp(now.turn or 0, if head > 0 then clamp(car.wheel_turn / 90, -1, 1) * 9 else 0, 5, dt)
    now.look = damp(now.look or 0, 0, if turned == 0 then 3 else 0, dt)
    now.look = clamp(now.look - turned, -120, 120)
    local r = math.rad(now.turn + (-now.look))
    local pos = car:point(at + lean + jolt)
    cam.pos = pos
    cam.target = car:point(at + lean + jolt * 0.4 + v3(math.sin(r) * 10, -0.35, -math.cos(r) * 10))
    cam.fov = fov + 6 * clamp(car.speed / 80, 0, 1)
    local side = car.right
    cam.roll = math.deg(math.asin(clamp(side.y, -1, 1))) * -0.75
    cam.focus = 25
end

-- Kameras am Rand der Strecke, jede sieht das Auto kommen und gehen
local function tv(s, car, dt)
    local cam, now = s.cam, s.now
    local t = world:track()
    local p = car.pos
    -- Zu weit weg ist sie erst, wenn das Auto vorbei ist: Bei hohem Tempo steht sie weiter als 95 m voraus
    local far = now.at and vector.magnitude(now.at - p) or 0
    local past = far > 95 and now.hold > 1 and vector.dot(car.vel, now.at - p) <= 0
    local gone = past or far > (now.reach or 0) + 15
    if not now.at or gone or (now.hold or 0) > 12 then
        local at
        if t and car.across then
            local ahead = car.along + 45 + clamp(car.speed, 0, 80) * 0.9
            local _, _, half = world:track_at(ahead, 0)
            local side = if math.floor(ahead / 170) % 2 == 0 then 1 else -1
            at = world:track_at(ahead, side * (half + 5.5))
        else
            at = p + car.forward * (35 + math.max(car.speed, 0)) + car.right * 8
        end
        at = v3(at.x, math.max(world:ground(at.x, at.z), at.y - 1) + 1.7 + (math.floor(at.x) % 3) * 1.4, at.z)
        now = { at = at, hold = 0, aim = p, fov = 30, reach = math.max(vector.magnitude(at - p), 95) }
        s.now = now
        cam:cut()
    end
    now.hold += dt
    local d = vector.magnitude(p - now.at)
    now.aim = now.aim + (p + UP * 0.6 + car.vel * 0.06 - now.aim) * (1 - math.exp(-14 * dt))
    now.fov = damp(now.fov, clamp(math.deg(math.atan2(4.6, d)) * 1.9, 7, 52), 5, dt)
    cam.pos, cam.target, cam.fov, cam.roll = now.at, now.aim, now.fov, 0
    cam.focus = d
end

-- Rückspiegel: eine zweite Kamera am Heck, deren Bild seitenverkehrt oben in der Mitte liegt. Sie kostet so viel wie
-- ein kleines Bild mehr, darum nur im Cockpit oder wo jemand sie will, und nie auf einem geteilten Bildschirm.
-- `C.glass`: wessen Spiegel gerade hängt. Am Anfang weiß niemand, ob noch einer von vorher da ist
C.glass = true
function C.mirror(s, car, view)
    local o = s.mirror
    local all = type(o) == "table" and o.views or { "cockpit" }
    if not o or C.film or (s.pane or 1) > 1 or cam.views > 1 or not table.find(all, view) then
        if C.glass and (C.glass == s or C.glass == true or C.film) then
            cam:mirror(nil)
            C.glass = nil
        end
        return
    end
    local at = if type(o) == "table" then { x = o.x, y = o.y, w = o.w, h = o.h } else {}
    local m, size = cam:mirror(at), car.size
    local tail = v3(0, size.y * 0.88, size.z * 0.44)
    m.pos, m.target = car:point(tail), car:point(tail + v3(0, -0.7, 10))
    m.fov, m.focus = 15, 40
    m.roll = math.deg(math.asin(clamp(car.right.y, -1, 1))) * 0.75
    if C.glass ~= s or s.now.view ~= view then m:cut() end
    C.glass = s
end

-- Wer in welchem Auto sitzt, erfährt das Auto: Dann fehlt im eigenen Bild der Mensch am Steuer
function C.sit(s, e)
    local n = s.pane or 1
    if s.sits and s.sits ~= e and s.sits.alive and s.sits.car then s.sits.car:sit(n, false) end
    if e and s.sits ~= e then e.car:sit(n, true) end
    s.sits = e
end

function C.step(s, car, dt)
    local view, now, p = s.view, s.now, car.pos
    -- Auf die Aufstellung oder weit zurück gesetzt: Sie springt mit, statt sich dorthin zu drehen
    local far = now.was and vector.magnitude(p - now.was) or 0
    local jumps = not C.film and far > 8 + vector.magnitude(car.vel) * 2 * (time.now - (now.when or 0))
    if now.view ~= view or jumps then C.cut(s) end
    local size = car.size
    if view == "bonnet" then
        mounted(s, car, v3(0, size.y * 0.86, -size.z * 0.13), 56, 0.3, dt)
    elseif view == "bumper" then
        mounted(s, car, v3(0, 0.55, -size.z * 0.49), 58, 0, dt)
    elseif view == "cockpit" then
        mounted(s, car, car.eyes, 58, 1, dt)
    elseif view == "tv" then
        tv(s, car, dt)
    elseif shots[view] then
        shots[view](s, car, dt)
    else
        chase(s, car, C.set[view] or C.set.chase, dt)
    end
    C.mirror(s, car, view)
    s.now.view, s.now.was, s.now.when = view, p, time.now
    C.sit(s, if view == "cockpit" then car.entity else nil)
    s.cam.see_through = 0
end
return C

-- Einstellungen einer Wiederholung: aus dem Hubschrauber, neben dem Auto her, an der Karosserie. Zum Fahren taugen sie
-- nicht, deshalb wechselt die Taste nicht zu ihnen. `drive.view = "heli"` geht trotzdem.
local S = {}

local function noise(t, k)
    return math.sin(t * 5.3 + k * 1.7) * 0.5 + math.sin(t * 11.9 + k * 3.1) * 0.3 + math.sin(t * 26.1 + k * 5.3) * 0.2
end
-- Nichts zwischen Kamera und Auto
local function clear(car, from, to)
    local way = to - from
    local far = vector.magnitude(way)
    local hit = world:ray(from + way / far * car.size.z * 0.6, way, far)
    return not hit or hit.entity == car.entity
end

-- Schräg von oben, langsam um das Auto herum
function S.heli(s, car, dt)
    local cam, now = s.cam, s.now
    local p = car.pos
    if not now.yaw then
        now.yaw, now.aim = yaw_to(v3(), car.forward) + 25, p
        now.sign = if math.floor(p.x + p.z) % 2 == 0 then 1 else -1
    end
    now.yaw += dt * 5 * now.sign
    now.aim += (p + car.vel * 0.12 - now.aim) * (1 - math.exp(-6 * dt))
    local t = time.now
    local at = now.aim - dir_of(now.yaw) * 34 + UP * 27 + v3(noise(t, 1), noise(t, 2), noise(t, 3)) * 0.12
    cam.pos, cam.target, cam.fov, cam.roll = at, now.aim + UP * 0.4, 22, 0
    cam.focus = vector.magnitude(at - p)
end

-- Neben dem Auto her, dicht über dem Boden, und langsam an ihm entlang nach vorn
function S.side(s, car, dt)
    local cam, now, size = s.cam, s.now, car.size
    if not now.way then
        now.way, now.sign = 0, 1
        local far = v3(size.x * 0.5 + 3.4, 0.6, 0)
        if not clear(car, car:point(v3(0, 0.6, 0)), car:point(far)) then now.sign = -1 end
    end
    now.way = math.min(now.way + dt / 7, 1)
    local along = lerp(size.z * 0.9, -size.z * 1.1, smooth(now.way))
    local at = car:point(v3(now.sign * (size.x * 0.5 + 3.4), 0.55, along))
    at = v3(at.x, math.max(at.y, world:ground(at.x, at.z) + 0.3), at.z)
    local t = time.now
    cam.pos = at + v3(noise(t, 1), noise(t, 2), noise(t, 3)) * 0.025
    cam.target = car:point(v3(0, size.y * 0.42, -size.z * 0.12))
    cam.fov, cam.roll = 46, 0
    cam.focus = vector.magnitude(at - car.pos) - size.x * 0.4
end

-- Fest an der Karosserie: Stelle, Blickpunkt und Öffnung
local function fixed(s, car, at, look, fov)
    local cam, now = s.cam, s.now
    now.shake = damp(now.shake or 0, clamp(car.kick * 0.3, 0, 0.6) + (car.speed / 80) ^ 2 * 0.3, 12, time.dt)
    local t = time.now
    local jolt = v3(noise(t, 1), noise(t, 2), 0) * now.shake * 0.007
    cam.pos, cam.target, cam.fov = car:point(at + jolt), car:point(look + jolt * 0.5), fov
    cam.roll = math.deg(math.asin(clamp(car.right.y, -1, 1))) * -0.9
    cam.focus = vector.magnitude(look - at)
end
-- Neben der Tür tief nach vorn: das lenkende Rad
function S.wheel(s, car)
    local size = car.size
    fixed(s, car, v3(size.x * 0.5 + 0.34, 0.62, size.z * 0.2), v3(size.x * 0.5 - 0.1, 0.34, -size.z * 0.42), 58)
end
-- Vom Dach nach hinten: die Verfolger
function S.back(s, car)
    local size = car.size
    fixed(s, car, v3(0, size.y + 0.16, size.z * 0.12), v3(0, 0.7, 14), 50)
end
-- Vor der Haube, Blick zurück auf Scheibe und Fahrer
function S.nose(s, car)
    local size = car.size
    fixed(s, car, v3(size.x * 0.42, size.y * 0.72, -size.z * 0.5 - 1.5), v3(-0.1, size.y * 0.62, 0), 48)
end
return S

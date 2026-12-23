-- Die Rechnung hinter skald/move: ein Schritt aus Zustand, Befehl und dem, was die Figur spürt. Sie fragt weder die
-- Welt noch die Eingabe. So kann ein Netzspiel sie auf beiden Seiten gleich rechnen und nachholen.
--   s  Zustand, nur Zahlen, Texte und Ja/Nein (F.fresh)
--   c  Befehl: x, z (Richtung, Länge 0 bis 1), jump, dash, look, slide (Drücken), held, sprint, crouch (Halten)
--   w  Gespür: on (steht), vy, room (Platz zum Aufstehen), side (Wand −1, 1 oder 0), nx, nz (ihre Normale)
-- Nachher stehen in s: vx, vz = waagrechte Geschwindigkeit, up = neue senkrechte oder nil, g = Fallbeschleunigung,
-- low = Höhe des Umrisses, yaw = Blick. Rückgabe: Liste der Vorfälle.
local F = {}

F.keys = {
    speed = 4.4, sprint = 1.55, slow = 0.45, accel = 45, stop = 40, air = 0.35, turn = 720, strafe = false,
    gravity = 19, fall = 1.35, jump = 6.4, jumps = 1, late = 0.1, early = 0.13, crouch = 0.6, slide = false,
    wall = false, dash = false,
}
local MORE = {
    slide = { speed = 1.35, secs = 0.9, turn = 1.4 },
    wall = { secs = 1.3, speed = 1.1, up = 2.4, off = 5, pull = 0.16 },
    dash = { speed = 16, secs = 0.16, wait = 0.8, air = 1 },
}
-- Angaben prüfen und ergänzen
function F.options(raw, where)
    local o = table.clone(F.keys)
    for k, v in raw or {} do
        local d = F.keys[k]
        if d == nil then error(`{where} has no option '{k}', see building-blocks.md`, 0) end
        if type(v) ~= type(d) and not MORE[k] then error(`{where}: '{k}' has to be a {type(d)}`, 0) end
        o[k] = v
    end
    for k, d in MORE do
        if not o[k] then continue end
        local own = if type(o[k]) == "table" then o[k] else {}
        o[k] = table.clone(d)
        for n, v in own do
            if d[n] == nil then error(`{where}: {k} has no option '{n}', see building-blocks.md`, 0) end
            o[k][n] = v
        end
    end
    return o
end
function F.fresh(yaw)
    return {
        name = "ground", t = 0, vx = 0, vz = 0, air = 0, asked = 9, left = 0, rise = false, side = 0, nx = 0, nz = 0,
        wx = 0, wz = 0, rest = 0, dashes = 0, low = 1, yaw = yaw or 0, g = 19, dx = 0, dz = 0, fast = 0,
    }
end

local function len(x, z) return math.sqrt(x * x + z * z) end
local function go(s, name, list, what)
    if s.name == name then return end
    s.name, s.t = name, 0
    if what then table.insert(list, what) end
end
-- Geschwindigkeit mit höchstens `step` an (x, z) heran
local function toward(s, x, z, step)
    local dx, dz = x - s.vx, z - s.vz
    local d = len(dx, dz)
    local k = if d > step then step / d else 1
    s.vx += dx * k
    s.vz += dz * k
end
-- Laufen am Boden und in der Luft
local function walk(s, o, c, dt, fast)
    local x, z = c.x * fast, c.z * fast
    local push = len(c.x, c.z)
    if s.name ~= "air" then
        toward(s, x, z, (if push < 0.05 or s.vx * x + s.vz * z < 0 then o.stop else o.accel) * dt)
        return
    end
    local v = len(s.vx, s.vz)
    local rate = o.accel * o.air
    if push < 0.05 then
        rate = o.stop * o.air * 0.25 -- wer loslässt, fliegt weiter
    elseif v > fast * push and s.vx * c.x + s.vz * c.z > 0 then
        -- Schwung aus Rutschen, Wand und Ausfall bleibt, lenken lässt er sich trotzdem
        x, z = c.x * v / push, c.z * v / push
    end
    toward(s, x, z, rate * dt)
end

local function jump(s, o, c, w, list)
    if s.asked > o.early then return end
    if s.name == "wall" then
        -- Von der Wand weg, der Schwung bleibt
        s.vx += s.nx * o.wall.off
        s.vz += s.nz * o.wall.off
        s.up, s.wx, s.wz = o.jump, s.nx, s.nz
    elseif s.air <= o.late and s.name ~= "dash" then
        if s.low < 1 and not w.room then return end
        s.up, s.left = o.jump, o.jumps - 1
    elseif s.left > 0 and s.name == "air" then
        s.left -= 1
        s.up = o.jump * 0.94
        -- In der Luft darf der Sprung die Richtung wechseln
        local v = len(s.vx, s.vz)
        if len(c.x, c.z) > 0.3 then s.vx, s.vz = c.x * v, c.z * v end
    else
        return
    end
    table.insert(list, "jump")
    go(s, "air", list)
    s.asked, s.air, s.rise = 9, 9, true
end

local function wall(s, o, c, w, list)
    local v = len(s.vx, s.vz)
    local along = s.vz * w.nx - s.vx * w.nz -- Weg entlang der Wand, mit Vorzeichen
    if s.name == "air" then
        local same = s.wx * w.nx + s.wz * w.nz > 0.8 -- nicht zweimal hintereinander an dieselbe
        local off = c.x * w.nx + c.z * w.nz > 0.4 -- will weg von ihr
        local slow = math.abs(along) < o.speed * 0.6 or len(c.x, c.z) < 0.3
        if w.side == 0 or same or off or slow or w.vy < -7 then return end
        go(s, "wall", list, "wall")
        s.up = math.max(w.vy, o.wall.up)
        s.fast = math.max(o.speed * o.sprint * o.wall.speed, math.min(v, o.speed * o.sprint * 1.35))
        s.left = o.jumps - 1
    end
    if w.side == 0 or c.x * w.nx + c.z * w.nz > 0.75 or s.t > o.wall.secs then
        s.wx, s.wz = s.nx, s.nz
        go(s, "air", list)
        return
    end
    s.side, s.nx, s.nz = w.side, w.nx, w.nz
    local dir = if along < 0 then -1 else 1
    -- Ein wenig zur Wand hin, damit sie an Ecken und Bögen dranbleibt
    s.vx = -w.nz * dir * s.fast - w.nx * 1.2
    s.vz = w.nx * dir * s.fast - w.nz * 1.2
end

-- Ausfall: eine kurze Strecke mit voller Kraft
local function dash(s, o, c, w, list)
    local push = len(c.x, c.z)
    if c.dash and s.rest == 0 and (w.on or s.dashes > 0) and s.name ~= "dash" then
        if not w.on then s.dashes -= 1 end
        local r = math.rad(s.yaw)
        s.dx = if push > 0.1 then c.x / push else -math.sin(r)
        s.dz = if push > 0.1 then c.z / push else -math.cos(r)
        s.rest = o.dash.wait + o.dash.secs
        go(s, "dash", list, "dash")
    end
    if s.name ~= "dash" then return end
    s.vx, s.vz, s.up, s.g = s.dx * o.dash.speed, s.dz * o.dash.speed, 0, 0
    if s.t >= o.dash.secs then
        s.vx, s.vz = s.dx * o.speed * o.sprint, s.dz * o.speed * o.sprint
        go(s, if w.on then "ground" else "air", list)
        s.air = if w.on then 0 else 9
    end
end

-- Ducken und rutschen
local function duck(s, o, c, w, list, dt)
    local v, push = len(s.vx, s.vz), len(c.x, c.z)
    if o.slide and c.slide and s.name == "ground" and v > o.speed * 1.1 then
        s.fast = math.max(v, o.speed * o.sprint) * o.slide.speed
        s.dx, s.dz = s.vx / v, s.vz / v
        go(s, "slide", list, "slide")
    end
    if s.name == "slide" then
        local k = s.t / o.slide.secs
        if push > 0.1 then
            -- Lenken, ohne zu bremsen
            local q = math.min(o.slide.turn * dt, 1)
            s.dx += (c.x / push - s.dx) * q
            s.dz += (c.z / push - s.dz) * q
            local d = math.max(len(s.dx, s.dz), 0.01)
            s.dx, s.dz = s.dx / d, s.dz / d
        end
        local now = s.fast + (o.speed * o.slow - s.fast) * k * k
        s.vx, s.vz = s.dx * now, s.dz * now
        if k >= 1 or not c.crouch and k > 0.35 then go(s, "crouch", list) end
    elseif c.crouch and s.name == "ground" then
        go(s, "crouch", list, "crouch")
    end
    if s.name == "crouch" and not c.crouch and w.room then go(s, "ground", list, "stand") end
end

function F.step(s, o, c, w, dt)
    local list = {}
    s.up = nil
    s.t += dt
    s.rest = math.max(s.rest - dt, 0)
    s.asked = if c.jump then 0 else s.asked + dt
    if w.on and s.name ~= "dash" then
        if s.name == "air" or s.name == "wall" then go(s, "ground", list, "land") end
        s.air, s.left, s.wx, s.wz, s.rise = 0, o.jumps - 1, 0, 0, false
        if o.dash then s.dashes = o.dash.air end
    elseif not w.on then
        s.air += dt
        if s.air > 0.05 and s.name ~= "dash" and s.name ~= "wall" then go(s, "air", list) end
    end
    if w.vy <= 0 then s.rise = false end
    if o.dash then dash(s, o, c, w, list) end
    if s.name == "ground" or s.name == "crouch" or s.name == "slide" then duck(s, o, c, w, list, dt) end
    jump(s, o, c, w, list)
    if o.wall and (s.name == "wall" or s.name == "air") and not s.up then wall(s, o, c, w, list) end
    if s.name == "ground" or s.name == "crouch" or s.name == "air" then
        walk(s, o, c, dt, o.speed * (if s.name == "crouch" then o.slow elseif c.sprint then o.sprint else 1))
    end
    -- Beim Fallen zieht es stärker, bei losgelassener Taste endet der Sprung früher
    if s.name == "wall" then
        s.g = o.gravity * o.wall.pull
    elseif s.name ~= "dash" then
        local vy = s.up or w.vy
        s.g = o.gravity * (if vy < 0 then o.fall elseif s.rise and c.held == false then 2.4 else 1)
    end
    -- Geduckt bleibt sie auch in der Luft, bis Platz ist
    local low = s.name == "crouch" or s.name == "slide" or (s.low < 1 and not w.room)
    s.low = if low then o.crouch else 1
    local push = len(c.x, c.z)
    if o.strafe then
        s.yaw = c.look or s.yaw
        return list
    end
    local x, z = if push > 0.1 then c.x else s.vx, if push > 0.1 then c.z else s.vz
    if s.name == "wall" or s.name == "slide" then x, z = s.vx, s.vz end
    if len(x, z) > 0.1 and (push > 0.1 or s.name ~= "air") then
        local d = (math.deg(math.atan2(-x, -z)) - s.yaw + 180) % 360 - 180
        s.yaw += math.clamp(d, -o.turn * dt, o.turn * dt)
    end
    return list
end

return F

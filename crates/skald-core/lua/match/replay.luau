-- Zuschauen: Wer gefallen ist, sieht aus der Aufzeichnung noch einmal, wie es kam, danach den anderen zu.
local shooter = require("skald/shooter")
local play = require("skald/shooter/play")
local R = { busy = false, film = false, label = nil, sub = nil, keep = 9, secs = 4.2, wait = 1.3, on = true }
local g_now

-- Einschalten: die letzten Sekunden behalten
function R.start(g, o)
    o = o or {}
    g.eyes, g_now = R, g
    R.busy, R.film, R.label, R.who, R.t = false, false, nil, nil, 0
    if o.film ~= false then tape:keep(R.keep) end
end
-- Den, durch dessen Augen man sah, wieder zeigen. Er kann inzwischen gegangen sein
local function shown()
    if R.last and R.last.e.alive then R.last.e.unseen = false end
    R.last = nil
end
local function free(g)
    if R.film then tape:stop() end
    R.busy, R.film, R.label, R.sub, R.who = false, false, nil, nil, nil
end
local function others(g)
    local out = {}
    for _, q in g.players do
        if q ~= g.me and q.alive and (g.me.team == "" or q.team == g.me.team) then table.insert(out, q) end
    end
    return out
end

-- Der Tod noch einmal, über die Schulter dessen, der geschossen hat. Am Ende langsamer
local function film(g)
    local d = R.death
    local ago = time.now - d.t + R.secs - 0.6
    local ok = pcall(function()
        tape:play({ ago = ago, secs = R.secs, speed = { { 0, 1 }, { R.secs - 1.3, 1 }, { R.secs - 0.8, 0.35 } } })
    end)
    if not ok then return false end
    R.film, R.busy, R.eye = true, true, nil
    R.label, R.sub = `{d.by.name}`, d.what
    play.rest(true)
    cam:cut()
    return true
end
local function show_film(g, dt)
    local d, ago = R.death, tape.time
    if not ago then
        R.film, R.label, R.sub = false, nil, nil
        return
    end
    local a, b = tape:pose(d.by.e, ago), tape:pose(g.me.e, ago)
    if not a or not b then return end
    local from, to = a.pos + v3(0, 1.62, 0), b.pos + v3(0, 1.15, 0)
    local way = to - from
    local dir = if vector.magnitude(way) > 0.5 then vector.normalize(way) else dir_of(a.yaw)
    local right = vector.normalize(vector.cross(dir, UP))
    local eye = from - dir * 1.5 + right * 0.42 + UP * 0.12
    local wall = world:ray(from, eye - from, vector.magnitude(eye - from) + 0.15)
    if wall then eye = from + vector.normalize(eye - from) * math.max(wall.dist - 0.15, 0.1) end
    R.eye = if R.eye then damp(R.eye, eye, 14, time.real_dt) else eye
    R.look = if R.look and R.eye ~= eye then damp(R.look, to, 16, time.real_dt) else to
    cam.pos, cam.target, cam.roll = R.eye, R.look, 0
    cam.fov = damp(cam.fov, if vector.magnitude(way) > 18 then 30 else 44, 4, time.real_dt)
end

-- Bei jemandem zusehen: durch seine Augen oder von hinten
local function follow(g, dt)
    local q = R.who
    local all = others(g)
    if not q or not q.alive or not q.e.alive then
        q = all[1]
        R.who = q
        cam:cut()
    end
    local step = (if input:pressed("attack") then 1 else 0) - (if input:pressed("heavy") then 1 else 0)
    if step ~= 0 and #all > 0 then
        q = all[((table.find(all, q) or 1) - 1 + step) % #all + 1]
        R.who = q
        cam:cut()
    end
    if not q then
        R.busy, R.label = false, nil
        return
    end
    if input:pressed("use") then
        R.close = not R.close
        cam:cut()
    end
    R.busy, R.label, R.sub = true, q.name, `{ui:key("attack")} next   {ui:key("use")} view`
    local s = q.s
    local dir = s:aim()
    local eye = s:eye()
    if not R.close then
        local back = eye - dir * 2.6 + s.e.right * 0.45 + UP * 0.2
        local h = world:ray(eye, back - eye, 2.9)
        if h then back = eye + vector.normalize(back - eye) * math.max(0.4, h.dist - 0.25) end
        eye = back
    end
    if R.last ~= s then shown() end
    s.e.unseen = R.close or false
    R.last = s
    cam.pos, cam.target, cam.roll, cam.fov = eye, eye + dir * 5, 0, 52
end
function R.watch(g, p)
    g.eyes = R
    R.who, R.busy = p, true
end

function R.update(g, dt)
    local me = g.me
    if not me or shooter.player ~= me.s then return end
    if me.alive then
        if R.busy then
            free(g)
            shown()
            play.rest(false)
        end
        R.death = nil
        return
    end
    if R.film then
        show_film(g, dt)
        if input:pressed("skip") or input:pressed("jump") then
            tape:stop()
            R.film, R.label, R.sub = false, nil, nil
        end
        return
    end
    local d = R.death
    if d and not d.shown and R.on and tape.on and d.by and time.now - d.t > R.wait then
        d.shown = true
        if me.back > 1 and film(g) then return end
    end
    if (not d or d.shown or not R.on) and me.back > 30 then follow(g, dt) end
end
on("match:kill", function(ev)
    local g = g_now
    if not g or ev.p ~= g.me then return end
    local by = ev.by and ev.by ~= ev.p and ev.by or nil
    local what = ""
    if ev.weapon and ev.weapon ~= "" then
        local ok, w = pcall(shooter.arms.load, ev.weapon)
        what = if ok then w.title else ""
        if ev.dist then what ..= `, {math.floor(ev.dist)} m` end
    end
    R.death = { t = time.now, by = by, what = what }
end)

return R

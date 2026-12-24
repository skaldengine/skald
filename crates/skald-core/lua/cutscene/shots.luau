-- Eine Einstellung als Bewegung der Kamera: { secs, at(t), side(t, vorher) }, siehe skald/camera/moves.
local moves = require("skald/camera/moves")
local rigs = require("skald/cutscene/rigs")
local S = {}

-- Brennweite eines Vollformats in Millimetern als senkrechter Bildwinkel
function S.lens(mm) return math.deg(2 * math.atan(12 / mm)) end

function S.thing(name) return world:find(name) or error(`the scene has no entity '{name}'`, 0) end
-- "name", "name:knochen" oder [x, y, z]. Ein Name wird zu einer Funktion, die sagt, wo er gerade ist
function S.point(p, off)
    if type(p) ~= "string" then return v3(p[1], p[2], p[3]) end
    local name, bone = string.match(p, "^([^:]+):?(.*)$")
    local e = S.thing(name or p)
    local o = if off then v3(off[1], off[2], off[3]) else v3()
    -- Wer mitten in der Szene verschwindet, bleibt für die Kamera dort, wo er war
    local last = e.pos + o
    return function()
        if e.alive then last = (if bone ~= "" then e:bone(bone) else e.pos) + o end
        return last
    end, e
end
local function moving(p) return if type(p) == "function" then p else function() return p end end

-- `on = "wagen"`: Punkte zählen in den Achsen dieses Dings (rechts, hoch, zurück), die Kamera fährt mit
local function riding(name)
    if not name then return nil end
    local e = S.thing(name)
    local at, yaw = e.smooth_pos, e.yaw
    return function(p)
        if e.alive then
            at, yaw = e.smooth_pos, e.yaw
        end
        local ahead = dir_of(yaw)
        return at + vector.cross(ahead, UP) * p.x + UP * p.y - ahead * p.z
    end
end
-- Schärfe wandert zwischen Zielen: focus_pull = [{ t = 0, at = "mara:head" }, { t = 2, at = "tor" }]
local function puller(list)
    local at = {}
    for i, k in list do
        at[i] = moving((S.point(k.at)))
    end
    return function(t, pos)
        local i = 1
        while list[i + 1] and t >= list[i + 1].t - (list[i + 1].time or 0.8) do
            i += 1
        end
        local far = function(k) return vector.magnitude(at[k]() - pos) end
        if i == 1 then return far(1) end
        local secs = list[i].time or 0.8
        return moves.pull(far(i - 1), far(i), smooth((t - (list[i].t - secs)) / math.max(secs, 1e-3)))
    end
end
-- Fahrt vom Set um ein Ziel
local function rigged(s, pull)
    local at, thing = S.point(s.rig.at, s.rig.off)
    local f = rigs.make(s.rig, moving(at), thing)
    local f0 = s.fov or 40
    local f1 = s.fov_to or f0
    return {
        secs = s.time,
        at = function(t)
            local k = if s.linear then t / s.time else smooth(t / s.time)
            local pos, look, fov = f(k)
            return {
                pos = pos, target = look, fov = fov or lerp(f0, f1, k), roll = s.roll or 0, aperture = s.aperture or 0,
                focus = if pull then pull(t, pos) else vector.magnitude(look - pos),
            }
        end,
    }
end
local function flying(s, glide)
    for _, k in s.key do
        if k.lens then k.fov = S.lens(k.lens) end
    end
    -- Vom jetzigen Blick aus geht nur, wo dieselben Achsen gelten
    local here = not s.on and (glide or s.cut == false) and s.key[1].t > 0
    local f = moves.flight(s.key, { cut = not here, to = riding(s.on), find = S.point })
    f.glides = here
    return f
end
local function straight(s, pull)
    local v = function(p) return if p then v3(p[1], p[2], p[3]) else nil end
    local ride = riding(s.on)
    local look, ahead = S.point(s.look, s.look_off), if s.look_to then S.point(s.look_to, s.look_to_off) else nil
    if ride then
        -- Stellen fahren mit, benannte Dinge stehen, wo sie sind
        local with = function(p) return if type(p) == "vector" then function() return ride(p) end else p end
        look, ahead = with(look), with(ahead)
    end
    local f = moves.line({
        from = v(s.from), to = v(s.to), look = look, look_to = ahead, fov = s.fov, fov_to = s.fov_to, time = s.time,
        roll = s.roll, aperture = s.aperture, linear = s.linear, clear = s.clear,
    })
    local ring = if s.focus then moving((S.point(s.focus))) else nil
    local at = f.at
    f.at = function(t)
        local p = at(t)
        if ride then p.pos = ride(p.pos) end
        p.focus = if pull then pull(t, p.pos) else vector.magnitude((if ring then ring() else p.target) - p.pos)
        return p
    end
    return f
end
-- glide: Die Kamera kommt weich aus dem Bild davor. `glides` am Ergebnis: Das macht der Flug schon selbst
function S.make(s, glide)
    if s.lens then s.fov = S.lens(s.lens) end
    if s.lens_to then s.fov_to = S.lens(s.lens_to) end
    if s.key then return flying(s, glide) end
    local pull = if s.focus_pull then puller(s.focus_pull) else nil
    return if s.rig then rigged(s, pull) else straight(s, pull)
end

return S

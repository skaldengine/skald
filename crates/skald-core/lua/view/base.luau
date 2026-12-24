-- Was alle Ansichten gemeinsam haben: Angaben, Ziel, Hindernisse, Rückstoß, weiche Übergänge.
local camera = require("skald/camera")
local moves = require("skald/camera/moves")
local B = {}
B.__index = B

-- Gemeinsame Angaben jeder Ansicht. false: ohne Vorgabe
local SHARED = { yaw = false, cam = false, height = 0, fov = 50 }

function B.options(k, raw)
    local o = table.clone(SHARED)
    for n, v in k.keys do
        o[n] = v
    end
    for n, v in raw or {} do
        if o[n] == nil then
            local l = {}
            for key in o do
                table.insert(l, key)
            end
            table.sort(l)
            error(`the view '{k.name}' has no option '{n}'. It has: {table.concat(l, ", ")}`, 0)
        end
        o[n] = v
    end
    return o
end
-- Ohne Angabe schaut sie, wohin die Figur schaut
function B:face()
    local t = self.target
    if self.o.yaw == false and type(t) == "userdata" then self.yaw = t.yaw end
end
-- Figuren, um die es geht
function B:list()
    local t = self.target
    if type(t) ~= "table" then return if t and t.alive then { t } else {} end
    local out = {}
    for _, e in t do
        if e.alive then table.insert(out, e) end
    end
    return out
end
-- Mitte aller Ziele, `height` über ihren Füßen, und wie weit sie auseinander sind
function B:center(height)
    local l = self:list()
    if #l == 0 then return self.mid or v3(), 0 end
    local low, high = l[1].smooth_pos, l[1].smooth_pos
    for _, e in l do
        low, high = vector.min(low, e.smooth_pos), vector.max(high, e.smooth_pos)
    end
    self.mid = (low + high) * 0.5 + UP * height * l[1].scale
    return self.mid, vector.magnitude(high - low)
end
-- Bis wohin die Sicht von `from` in Richtung `back` frei ist
function B:free(from, back, want, dt)
    local right = vector.cross(UP, back)
    local free, t = want, self.target
    -- Was man ansieht, steht nicht im Weg
    local past = if type(t) == "userdata" and t.alive then { ignore = t } else nil
    for _, o in { v3(), right * 0.25, right * -0.25, UP * 0.2 } do
        local hit = world:ray(from + o, back, want + 0.3, past)
        if hit then free = math.min(free, math.max(hit.dist - 0.3, 0.45)) end
    end
    -- Sofort heran, langsam zurück
    local now = self.now or want
    self.now = math.min(free, damp(now, free, if free < now then 30 else 3, dt))
    return self.now
end
-- Weich hinterher: seitlich schnell, in der Höhe ruhig. Nach einem weiten Sprung gleich dorthin
function B:ease(p, side, up, dt)
    local s = self.soft
    if not s or vector.magnitude(s - p) > 8 then
        self.soft = p
        return p
    end
    local k, ky = 1 - math.exp(-side * dt), 1 - math.exp(-up * dt)
    self.soft = v3(lerp(s.x, p.x, k), lerp(s.y, p.y, ky), lerp(s.z, p.z, k))
    return self.soft
end
function B:look(input, dt)
    -- Eine Zwischenszene ist vorbei und sagt, wohin es danach geht
    if camera.turn and self.cam == cam then
        local yaw, pitch = camera.turned(self.target)
        self.yaw, self.pitch = yaw or self.yaw, clamp(pitch or self.pitch, self.o.low, self.o.high)
    end
    if not input then return end
    self.yaw -= input.look_x
    self.pitch = clamp(self.pitch + input.look_y, self.o.low, self.o.high)
end
-- Rad und Zoom: `rate` je Raste
function B:zooms(input, v, rate)
    if not input or input.wheel == 0 then return v end
    return clamp(v * rate ^ input.wheel, self.o.zoom[1], self.o.zoom[2])
end
-- Blickrichtung. Neigung nach unten ist positiv
function B.aim(yaw, pitch)
    local r = math.rad(pitch)
    return dir_of(yaw) * math.cos(r) - UP * math.sin(r)
end
function B:right() return vector.cross(dir_of(self.yaw), UP) end
function B:way(x, y)
    local v = dir_of(self.yaw) * y + self:right() * x
    local size = vector.magnitude(v)
    return if size > 1 then v / size else v
end
function B:kick(up, side)
    self.kick_up += up
    self.kick_side += side or 0
end
function B:cut()
    self.soft, self.now, self.from = nil, nil, nil
    self.fresh = true
end
function B:blend(secs)
    local c = self.cam
    if c then self.from = { pos = c.pos, target = c.target, fov = c.fov, roll = c.roll, t = 0, s = secs or 0.8 } end
end
-- Was ein Gespräch oder eine Zwischenszene mit der Kamera des Spiels vorhat. true: Sie gehört noch ihnen
function B:yield()
    if self.cam ~= cam then return false end
    if camera.held then return true end
    if camera.from then self.from, camera.from = camera.from, nil end
    if camera.fresh then self.fresh, camera.fresh = true, false end
    -- Wer den Blick nicht dreht, braucht auch keinen neuen
    camera.turn = nil
    return false
end
-- Kamera setzen
function B:put(pos, target, fov, roll, dt)
    local k = math.exp(-9 * dt)
    self.kick_up *= k
    self.kick_side *= k
    local c = self.cam
    if not c or self:yield() then return end
    local p = { pos = pos, target = target, fov = fov, roll = roll }
    if self.from then
        local over
        p, over = moves.back(self.from, p, dt)
        if over then self.from = nil end
    end
    if self.fresh then
        self.fresh = false
        c:cut()
    end
    c.pos, c.target, c.fov, c.roll = p.pos, p.target, p.fov, p.roll
    if p.aperture then c.aperture = p.aperture end
    if p.sway then c.sway = p.sway end
end
-- Diese Ansicht wird nicht mehr gebraucht
function B:stop() end

return B

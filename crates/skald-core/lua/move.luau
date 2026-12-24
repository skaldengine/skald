-- Wie eine Figur läuft, springt, sich duckt, rutscht, an Wänden entlangläuft und ausfällt.
--   local m = require("skald/move").new(hero, { speed = 5, jumps = 2 })
--   function tick(dt) m:go(way, dt, { jump = input:pressed("jump"), held = input:down("jump") }) end
-- Die Rechnung steht in skald/move/feel, hier spürt die Figur die Welt und bekommt das Ergebnis.
local F = require("skald/move/feel")
local M = {}
local Move = {}
Move.__index = Move

-- Bewegungen, die gespielt werden, wenn die Figur sie hat. Die zweiten bleiben, solange der Zustand dauert
local ONCE = { "jump", "land", "dash" }
local LONG = { "slide", "crouch", "wall", "air" }

function M.new(e, o)
    if not e or e.height == 0 then error("skald/move needs a character, see characters/ in the documentation", 2) end
    local m = setmetatable({ e = e, o = F.options(o, "skald/move"), state = "ground", side = 0, clips = {} }, Move)
    m.s = F.fresh(e.yaw)
    for _, list in { ONCE, LONG } do
        for _, n in list do
            m.clips[n] = pcall(e.events, e, n)
        end
    end
    e.accel = 1000 -- anlaufen und bremsen rechnet feel
    return m
end

-- Wand neben der Figur: Seite und Normale
local function touch(m)
    local s, e = m.s, m.e
    local v = v3(s.vx, 0, s.vz)
    local fast = vector.magnitude(v)
    if fast < 1 then return 0, 0, 0 end
    local ahead = v / fast
    local right = vector.cross(ahead, UP)
    local from = e.pos + UP * e.height * 0.55
    local reach = e.radius + (if s.name == "wall" then 0.55 else 0.35)
    -- Zuerst die Seite, an der sie schon läuft
    local first = if s.name == "wall" and s.side ~= 0 then s.side else 1
    for _, side in { first, -first } do
        for _, lead in { 0, 0.7 } do
            local hit = world:ray(from, vector.normalize(right * side + ahead * lead), reach * (1 + lead * 0.4))
            if hit and math.abs(hit.normal.y) < 0.35 then
                local n = vector.normalize(flat(hit.normal))
                -- Frontal ist das keine Wand zum Entlanglaufen
                if vector.dot(n, ahead) > -0.8 then return side, n.x, n.z end
            end
        end
    end
    return 0, 0, 0
end

-- way: Richtung in der Welt, Länge 0 bis 1. Weitere Angaben: jump, held, sprint, crouch, dash, look
function Move:go(way, dt, c)
    if dt <= 0 or not self.e.alive then return end
    c = c or {}
    local e, s, o = self.e, self.s, self.o
    -- Was die Welt gebremst hat, ist auch hier weg
    local fast = math.sqrt(s.vx * s.vx + s.vz * s.vz)
    if self.last and fast > 0.5 then
        local d = (e.pos - self.last) / dt
        if (d.x * s.vx + d.z * s.vz) / fast < fast * 0.3 then
            local k = math.exp(-12 * dt)
            s.vx, s.vz = s.vx * k, s.vz * k
        end
    end
    self.last = e.pos
    local size = vector.magnitude(flat(way))
    if size > 1 then way = way / size end
    local side, nx, nz = 0, 0, 0
    if o.wall and not e.grounded then
        side, nx, nz = touch(self)
    end
    local crouch = c.crouch == true
    local w = { on = e.grounded, vy = e.jump, room = s.low == 1 or e:fits(1), side = side, nx = nx, nz = nz }
    local list = F.step(s, o, {
        x = way.x,
        z = way.z,
        jump = c.jump,
        held = c.held,
        sprint = c.sprint,
        crouch = crouch,
        slide = crouch and not self.crouched,
        dash = c.dash,
        look = c.look,
    }, w, dt)
    self.crouched = crouch
    e.vel = v3(s.vx, 0, s.vz)
    if s.up then e.jump = s.up end
    e.gravity, e.low, e.heading, e.yaw = s.g, s.low, s.yaw, s.yaw
    self.state, self.side = s.name, if s.name == "wall" then s.side else 0
    for _, what in list do
        if self.clips[what] and table.find(ONCE, what) then
            e:play(what, { fade = 0.08 })
            self.once, self.posed = what, nil
        end
        emit("moved", { who = e, what = what, speed = fast })
        if not e.alive then return end
    end
    self:pose()
end
-- Haltungen bleiben, solange der Zustand dauert
function Move:pose()
    local n = self.state
    if not self.clips[n] or not table.find(LONG, n) or n == "air" and self.s.air < 0.25 then n = nil end
    if n == self.posed then return end
    -- Der Absprung spielt zu Ende, sonst wäre er nie zu sehen
    if n == "air" and self.once and self.e.clip == self.once then return end
    self.once = nil
    if n then self.e:play(n, { fade = 0.14, hold = true }) else self.e:stop(0.18) end
    self.posed = n
end
-- Von außen werfen: Sprungfeder, Explosion, Schlag. `up` ersetzt die senkrechte Geschwindigkeit
function Move:push(v, up)
    local s = self.s
    s.vx += v.x
    s.vz += v.z
    up = up or (if v.y ~= 0 then v.y else nil)
    if up then
        self.e.jump = up
        s.name, s.t, s.air, s.rise, s.left = "air", 0, 9, false, self.o.jumps - 1
    end
end
-- Alles vergessen: nach einem Sprung an einen anderen Ort
function Move:reset()
    self.s = F.fresh(self.e.yaw)
    self.last, self.crouched = nil, false
    self.e.vel, self.e.low = v3(), 1
end

return M

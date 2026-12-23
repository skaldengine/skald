-- Arme und Waffe in der Ich-Ansicht: Lage, Zielen, Nachschwingen, Schritte, Rückstoß, Nachladen, bewegte Teile.
-- Alles kommt aus `[view]` der Waffe. Das Zeichnen vor dem Auge macht `e:view`.
local arms = require("skald/arms")
local H = {}
H.__index = H
-- `fill`: Aufhellung über der linken Schulter, die nur Arme und Waffe trifft. Wo es dunkel ist, wird sie schwächer
local M = { sway = 1, fill = 1, tone = { 1.0, 0.96, 0.90 } }
local OWN = 8 -- Lichtkanal

local function vec(t) return if t then v3(table.unpack(t)) else v3() end

function M.new(s)
    local h = setmetatable({ s = s, all = {}, lag = v3(), back = v3(), backv = v3(), tilt = v3(), tiltv = v3() }, H)
    h.move, h.run, h.near, h.air, h.airv, h.phase, h.cycle, h.duck = v3(), 0, 0, 0, 0, 0, 9, 0
    h:draw()
    return h
end
function H:remove()
    for _, e in self.all do
        if e.alive then e:remove() end
    end
    self.all, self.gun, self.left, self.right, self.parts = {}, nil, nil, nil, {}
    if self.lamp then self.lamp:remove() end
    self.lamp = nil
end
local function piece(h, model, on)
    local e = world:spawn({ model = model, pos = h.s:eye(), rt = false })
    e.channels = { 1, OWN }
    e:view({ on = on, fov = h.v.fov, view = h.s.seat.pane })
    table.insert(h.all, e)
    return e
end
-- Waffe wechseln: die alten Teile weg, die neuen von unten herein
function H:draw()
    local w = arms.now(self.s.arms)
    self:remove()
    self.w, self.v, self.name = w, w and w.view, w and w.name
    self.blow, self.cycle, self.spin = nil, 9, 0
    if not w or w.view.model == "" then return end
    local v = w.view
    self.gun = piece(self, v.model)
    self.right = v.hands[1] and v.hands[1] ~= "" and piece(self, v.hands[1], self.gun) or nil
    self.left = v.hands[2] and v.hands[2] ~= "" and piece(self, v.hands[2], self.gun) or nil
    for name, p in v.parts or {} do
        self.parts[name] = { e = piece(self, p.model, self.gun), p = p }
    end
    self:place(v3(0, -0.4, 0), v3())
    if M.fill <= 0 then return end
    self.lamp = world:spawn({ pos = self.s:eye(), light = {
        power = 0.001, radius = 0.12, range = 2, color = M.tone, channels = { OWN }, shadow = false, fog = 0,
    } })
    self.asked = 0
end
function H:shine(dt)
    if not self.lamp then return end
    self.asked -= dt
    if self.asked <= 0 then
        self.asked, self.lit = 0.3, clamp(self.s.e.lit, 0, 1)
    end
    self.bright = damp(self.bright or self.lit, self.lit, 4, dt)
    local cam = self.s.seat.cam
    local dir = vector.normalize(cam.target - cam.pos)
    self.lamp.pos = cam.pos + vector.cross(dir, UP) * -0.35 + UP * 0.40 - dir * 0.05
    self.lamp.power = M.fill * (0.12 + 0.88 * self.bright)
end
-- Mündung und Auswurf dort, wo man sie sieht
function H:muzzle() return self.gun:spot(vec(self.v.muzzle or self.w.hold.muzzle)) end
function H:port()
    local p = self.w.hold.eject
    return if self.gun and p then self.gun:spot(vec(p)) else self.s:eye()
end

-- Schlüsselbilder { t, pos, rot, left, … }: Werte zu einer Zeit, weich dazwischen. Was fehlt, ist 0
local function sample(keys, t, what)
    local a, b
    for _, k in keys do
        if k.t <= t then a = k else
            b = k
            break
        end
    end
    local va = if a and a[what] then vec(a[what]) else v3()
    if not b then return va end
    local vb = if b[what] then vec(b[what]) else v3()
    local t0 = if a then a.t else 0
    return va + (vb - va) * smooth((t - t0) / math.max(b.t - t0, 1e-3))
end

-- Schuss oder Hieb
function H:kick(w, ev)
    self.cycle = 0
    if w.kind == "blade" then
        self.swing = (self.swing or 0) % math.max(#self.v.blow, 1) + 1
        self.blow = 0
        return
    end
    local k, q = vec(self.v.kick), lerp(1, 0.55, self.s.arms.aim)
    -- Anfangstempo einer Feder, die nach etwa 50 ms umkehrt
    self.backv += v3(rand(-0.3, 0.3) * k.x + k.x, k.y * 0.4, k.z) * (52 * q)
    self.tiltv += v3(k.y * 1500 * q, rand(-1, 1) * k.z * 260 * q, rand(-1, 1) * k.z * 520 * q)
end
function H:reload(secs) self.blow = nil end
-- Die Klinge hat etwas getroffen: Sie bleibt kurz stecken
function H:struck(hit)
    if hit and self.blow then
        self.stick = 0.05
        cam:view(self.s.seat.pane):shake(0.1)
    end
end

function H:place(pos, rot)
    local v = self.v
    self.gun:view({ pos = pos, rot = rot, fov = v.fov })
end
local function spring(x, v, stiff, soft, dt)
    -- In kleinen Schritten, sonst schwingt eine harte Feder bei wenig Bildern auf
    local n = math.max(1, math.ceil(dt / 0.006))
    local h = dt / n
    for _ = 1, n do
        v += (x * -stiff - v * soft) * h
        x += v * h
    end
    return x, v
end

-- turned: um wie viele Grad der Blick in diesem Bild gedreht wurde
function H:update(dt, turned)
    local s, w = self.s, arms.now(self.s.arms)
    if (w and w.name) ~= self.name then self:draw() end
    if not self.gun or not self.gun.alive then return end
    self:shine(dt)
    local a, v, k = s.arms, self.v, self.v.weight * M.sway
    local q = smooth(a.aim)
    local free = lerp(1, 0.14, q)
    -- Dem Blick hinterher
    self.lag = damp(self.lag, v3(), 11, dt)
    self.lag += v3(clamp(turned[1], -9, 9), clamp(turned[2], -9, 9), 0) * 0.55
    local far = vector.magnitude(self.lag)
    if far > 7 then self.lag = self.lag * (7 / far) end
    -- Gehen, Laufen, Springen, Hocken
    local pace = if s.e.grounded then s:tempo() else 0
    self.phase += pace * dt * math.pi / 0.85
    local go = clamp(pace / 4.5, 0, 1.3) * free
    self.run = damp(self.run, if s.s.runs and a.since > 0.3 then 1 else 0, 9, dt)
    local cy, cx = (s.command_x or s.seat.input.x), s.seat.input.y
    self.move = damp(self.move, v3(cy, cx, 0), 7, dt)
    local rise = clamp(s.e.vel.y, -7, 7)
    self.airv += (rise * -0.35) * dt * 8
    self.air, self.airv = spring(self.air, self.airv, 120, 15, dt)
    self.duck = damp(self.duck, s.s.duck, 9, dt)
    local step = self.phase
    local breath = time.now * 1.5
    -- Vor einer Wand wird die Waffe an den Körper genommen
    local h = world:ray(s:eye(), s:aim(), 0.75)
    self.near = damp(self.near, if h and w.kind ~= "blade" then 1 - clamp((h.dist - 0.25) / 0.5, 0, 1) else 0, 10, dt)
    -- Rückstoß
    self.back, self.backv = spring(self.back, self.backv, 420, 34, dt)
    self.tilt, self.tiltv = spring(self.tilt, self.tiltv, 300, 26, dt)
    self.cycle += dt

    local pos = vec(v.pos) + (vec(v.aim) - vec(v.pos)) * q
    local rot = vec(v.rot) + (vec(v.aim_rot) - vec(v.rot)) * q
    -- Zwischen Hüfte und Auge ein kleiner Bogen
    local arc = math.sin(q * math.pi)
    pos += v3(0, -0.012 * arc, 0.01 * arc)
    rot += v3(0, 0, 5 * arc)
    pos += self.back
    rot += self.tilt
    pos += v3(self.lag.x * 0.0022, -self.lag.y * 0.0022, 0) * k * free
    rot += v3(-self.lag.y * 0.55, -self.lag.x * 0.55, self.lag.x * 0.7) * k * lerp(1, 0.2, q)
    pos += v3(math.sin(step) * 0.010, -math.abs(math.cos(step)) * 0.011 + 0.005, 0) * go * k
    rot += v3(math.sin(step * 2) * 0.5, math.sin(step) * 0.7, math.sin(step) * 1.1) * go * k
    pos += v3(self.move.x * -0.008, 0, self.move.y * 0.010) * free
    rot += v3(0, 0, self.move.x * -2.4) * free
    pos += v3(math.sin(breath * 0.5) * 0.0008, math.sin(breath) * 0.0016, 0) * lerp(1, 0.25, q)
    pos += v3(0, self.air * 0.05, 0) * free
    rot += v3(self.air * 5, 0, 0) * free
    pos += v3(-0.012, -0.008, 0.01) * self.duck * (1 - q)
    rot += v3(0, 0, 5) * self.duck * (1 - q)
    local r = self.run * (1 - q) * (if a.reload > 0 then 0 else 1)
    if w.kind == "blade" then r *= 0.3 end
    pos += v3(-0.045, -0.035, 0.05) * r + v3(math.sin(step) * 0.016, 0, 0) * r
    rot += v3(-14, 32, 10) * r
    pos += v3(0.0, -0.05, 0.10) * self.near
    rot += v3(34, 14, 8) * self.near * (1 - q * 0.5)
    -- Ziehen
    local e = if w.equip > 0 then smooth(clamp(a.equip / w.equip, 0, 1)) else 0
    pos += v3(0.02, -0.26, 0.06) * e
    rot += v3(-38, 0, 14) * e
    local hand = v3()
    -- Nachladen
    local keys, t = v.reload, nil
    if a.reload > 0 and a.whole > 0 then t = 1 - a.reload / a.whole end
    if t and #keys > 0 then
        pos += sample(keys, t, "pos")
        rot += sample(keys, t, "rot")
        hand = sample(keys, t, "left")
    elseif t then
        local d = math.sin(t * math.pi) ^ 0.5
        pos += v3(-0.02, -0.09, 0.03) * d
        rot += v3(18, 12, -16) * d
    end
    -- Hieb
    if self.blow then
        if (self.stick or 0) > 0 then
            self.stick -= dt
        else
            self.blow += dt
        end
        local path = v.blow[self.swing]
        if path and self.blow <= path[#path].t then
            pos += sample(path, self.blow, "pos")
            rot += sample(path, self.blow, "rot")
        else
            self.blow = nil
        end
    end
    self.gun.visible = not (w.aim.scope and a.aim > 0.92)
    self:place(pos, rot)
    hand += self:mechanics(a, w, keys, t)
    if self.left then
        local turn = if t then sample(keys, t, "turn") else v3()
        self.left:view({ on = self.gun, pos = hand, rot = turn, fov = v.fov })
    end
end
-- Bewegte Teile: Verschluss, Magazin, Trommel. Gibt zurück, wie weit ein Teil mit `hand` die linke Hand mitnimmt
function H:mechanics(a, w, keys, t)
    local along = v3()
    for name, x in self.parts do
        local p = x.p
        local at, turn = vec(p.pos), vec(p.rot)
        if p.fire then
            -- Zurück in einem Fünftel der Zeit, dann wieder vor
            local c = self.cycle / math.min(p.secs or 0.09, 60 / w.rate)
            local k = if c < 0.2 then c / 0.2 elseif c < 1 then 1 - (c - 0.2) / 0.8 else 0
            if p.lock and w.magazine > 0 and a.mags[a.at] <= 0 and not a.loaded then k = 1 end
            at += vec(p.fire) * k
        end
        if p.spin then
            -- Trommel: ein Teilstück je Schuss
            local c = smooth(clamp(self.cycle / 0.12, 0, 1))
            turn += vec(p.spin) * (a.shots - 1 + c)
        end
        if p.cycle and self.cycle < 60 / w.rate then
            local way = sample(p.cycle, self.cycle, "pos")
            at += way
            if p.hand then along += way end
            turn += sample(p.cycle, self.cycle, "rot")
        end
        if t then
            at += sample(keys, t, name)
            turn += sample(keys, t, `{name}_rot`)
        end
        x.e:view({ on = self.gun, pos = at, rot = turn, fov = self.v.fov })
    end
    return along
end

M.H = H
return M

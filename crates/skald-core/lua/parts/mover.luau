-- Fährt einen Weg ab: Aufzug, Bühne, Streife. Wer darauf steht, fährt mit
local P = require("skald/parts")
local Mover = {
    keys = {
        path = P.need("list"), speed = 2, secs = 0, wait = 1, loop = false, soft = true, needs = {}, any = false,
        start = 0, face = false,
    },
}
function Mover.new(e, o, p)
    if #o.path < 2 then error(`{p.where}.path needs at least two points`, 0) end
    local r = math.rad(p.yaw)
    local c, s, at = math.cos(r), math.sin(r), {}
    for i, q in o.path do
        if type(q) == "table" then q = v3(q[1], q[2], q[3]) end
        at[i] = v3(q.x * c + q.z * s, q.y, q.z * c - q.x * s)
    end
    -- Hin und zurück ist derselbe Weg, nur doppelt so lang
    local way = table.clone(at)
    if not o.loop then
        for i = #at - 1, 2, -1 do
            table.insert(way, at[i])
        end
    end
    local legs, whole = {}, 0
    for i, a in way do
        local b = way[i % #way + 1]
        legs[i] = { a = a, b = b, len = vector.magnitude(b - a) }
        whole += legs[i].len
    end
    local speed = if o.secs > 0 then whole / (if o.loop then 1 else 2) / o.secs else o.speed
    local round = 0
    for _, l in legs do
        l.secs = math.max(l.len / speed, 1e-3)
        round += l.secs + o.wait
    end
    return { legs = legs, round = round, t = o.start }
end
-- Wo es nach `t` Sekunden ist
function Mover:at(t)
    t %= self.round
    for _, l in self.legs do
        local go = t - self.o.wait
        if go < l.secs then
            local k = clamp(go / l.secs, 0, 1)
            return l.a + (l.b - l.a) * (if self.o.soft then smooth(k) else k), l
        end
        t = go - l.secs
    end
    return self.legs[1].a, self.legs[1]
end
function Mover:tick(dt)
    if P.ready(self) then self.t += dt end
    local pos, leg = self:at(self.t)
    self.e.pos = self.home + pos
    if self.o.face and leg.len > 0.01 then turn(self.e, yaw_to(leg.a, leg.b), 220, dt) end
end
function Mover:state() return { t = self.t } end
function Mover:restore(s) self.t = s.t end
return Mover

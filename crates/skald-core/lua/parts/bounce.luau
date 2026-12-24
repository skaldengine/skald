-- Wirft hoch, wer darauf steigt
local who = require("skald/who")
local Bounce = { keys = { up = 11, push = v3(), reach = 0.8, sound = "" } }
function Bounce.new() return { k = 0, base = 1 } end
function Bounce:tick(dt)
    local e, o = self.e, self.o
    for _, t in world:near(self.home, o.reach + 1.5) do
        local d = t.pos - self.home
        if t.height == 0 or vector.magnitude(flat(d)) > o.reach or d.y < -0.4 or d.y > 0.9 then continue end
        if not (t.grounded or t.vel.y < 0) then continue end
        local p = who.of(t)
        if p and p.move then p.move:push(flat(o.push), o.up) else t.jump = o.up end
        self.k = 1
        if o.sound ~= "" then audio:play(o.sound, { pos = self.home }) end
        emit("bounced", { who = e, by = t })
    end
    if self.k > 0 and e.alive then
        -- Erst zusammengedrückt, dann schwingt sie aus
        self.k = math.max(self.k - dt * 1.6, 0)
        e.pos = self.home + UP * 0.12 * math.sin(self.k * 22) * self.k
    end
end
return Bounce

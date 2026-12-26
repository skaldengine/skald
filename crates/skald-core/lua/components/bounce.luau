local who = require("skald/who")

local Bounce = component({
    up = slider(11, 0, 50, "m/s"),
    push = v3(),
    reach = slider(0.8, 0, 5, "m"),
    sound = "",
})
Bounce.main = "up"
Bounce.help = {
    "Throws up whoever steps on it",
    up = "How fast it throws up",
    push = "Direction and speed that it gives as well",
    reach = "Its size",
    sound = "Sound of a jump",
}

function Bounce:start() self.home, self.k = self.object.local_pos, 0 end
function Bounce:tick(dt)
    local e = self.object
    if self.k > 0 then e.local_pos = self.home end
    local at = e.pos
    for _, t in world:near(at, self.reach + 1.5) do
        local d = t.pos - at
        if t.height == 0 or vector.magnitude(flat(d)) > self.reach or d.y < -0.4 or d.y > 0.9 then continue end
        if not (t.grounded or t.vel.y < 0) then continue end
        local p = who.of(t)
        if p and p.move then p.move:push(flat(self.push), self.up) else t.jump = self.up end
        self.k = 1
        if self.sound ~= "" then audio:play(self.sound, { pos = at }) end
        emit("bounced", { who = e, by = t })
    end
    if self.k > 0 and e.alive then
        self.k = math.max(self.k - dt * 1.6, 0)
        e.local_pos = self.home + UP * 0.12 * math.sin(self.k * 22) * self.k
    end
end

return Bounce

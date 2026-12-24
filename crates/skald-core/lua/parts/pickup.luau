-- Wird eingesammelt, wer es berührt, bekommt etwas
local who = require("skald/who")
local Pickup = {
    keys = {
        score = "", worth = 1, item = "", count = 1, heal = 0, reach = 0.9, pull = 0, back = 0, spin = 90,
        float = 0.08, sound = "", color = { 1.0, 0.75, 0.25 },
    },
}
function Pickup.new(e) return { t = rand(0, 6), size = e.scale, k = 1, off = 0 } end
-- Kann dieser Spieler es gebrauchen?
local function give(self, by)
    local o = self.o
    if o.heal > 0 then
        local h = require("skald/health")
        local got = h.heal(by, o.heal)
        if got == 0 and o.score == "" and o.item == "" then return false end
    end
    if o.item ~= "" then
        local whose = require("skald/whose")
        if whose.as(whose.of(by), require("skald/bag").give, o.item, o.count) == 0 then return false end
    end
    if o.score ~= "" then require("skald/score").add(o.score, o.worth, by) end
    return true
end
local function show(self)
    local o, p = self.o, self.e.pos
    if o.sound ~= "" then audio:play(o.sound, { pos = p }) end
    local c = o.color
    fx:burst({
        kind = "funke",
        pos = p,
        count = 22,
        vel = UP * 1.6,
        spread = 2.4,
        size = 0.012,
        life = 0.5,
        gravity = 5,
        color = { c[1] * 6, c[2] * 6, c[3] * 6, 1 },
    })
end
function Pickup:tick(dt)
    local e, o = self.e, self.o
    if self.taken then
        if o.back <= 0 then return end
        self.off -= dt
        if self.off > 0 then return end
        self.taken, self.k, e.visible, e.pos = false, 0, true, self.home
        self.fly, self.fast = nil, nil
        if self.power then e.power, self.power = self.power, nil end
    end
    self.t += dt
    if self.k < 1 then
        self.k = math.min(self.k + dt * 3, 1)
        e.scale = self.size * smooth(self.k)
    end
    local p = who.near(self.home, true)
    if not p then return end
    local at = p.e.pos + UP * p.e.height * 0.5
    local far = vector.magnitude(at - (self.fly or self.home))
    if o.pull > 0 and (far < o.pull or self.fly) then
        self.fast = (self.fast or 2) + 26 * dt
        local from = self.fly or self.home
        self.fly = from + (at - from) * math.min(self.fast * dt / math.max(far, 0.01), 1)
    end
    local float = UP * math.sin(self.t * 2.1) * o.float
    e.pos = (self.fly or self.home) + float
    if o.spin ~= 0 then e.yaw = self.yaw + self.t * o.spin end
    if not who.touches(p.e, self.fly or self.home, o.reach) or p.dead then return end
    if not give(self, p.e) or not e.alive then return end
    show(self)
    self.taken, self.off, e.visible = true, o.back, false
    if e.power > 0 then self.power, e.power = e.power, 0 end
    emit("picked", { who = e, by = p.e, name = e.name })
    if o.back <= 0 then e:remove() end
end
function Pickup:state() return { taken = self.taken, off = self.off, power = self.power } end
function Pickup:restore(s)
    if not s.taken then return end
    local e, back = self.e, self.o.back
    if back <= 0 then
        e:remove()
        return
    end
    -- Es kommt wieder, nur noch nicht jetzt
    self.taken, self.off, self.power, e.visible = true, s.off or back, s.power, false
    if e.power > 0 then self.power, e.power = e.power, 0 end
end
return Pickup

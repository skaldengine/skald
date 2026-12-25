local who = require("skald/who")

local Pickup = component({
    score = "",
    worth = 1,
    item = "",
    count = 1,
    heal = 0,
    reach = slider(0.9, 0, 5, "m"),
    pull = slider(0, 0, 20, "m"),
    back = slider(0, 0, 120, "s"),
    spin = slider(90, -360, 360, "°/s"),
    float = slider(0.08, 0, 1, "m"),
    sound = "",
    color = { 1.0, 0.75, 0.25 },
})
Pickup.saves = { "taken", "off", "power", "home", "yaw" }
Pickup.help = {
    "Whoever touches it collects it",
    score = "Name of the score that grows",
    worth = "How much the score grows",
    item = "Item that goes into the bag",
    count = "How many of the item",
    heal = "Health that it gives back",
    reach = "How close a player has to be",
    pull = "From this distance on it flies to the player, 0 never does",
    back = "Comes back after this time, 0 is gone for good",
    spin = "How fast it turns",
    float = "How far it floats up and down",
    sound = "Sound of collecting it",
    color = "Colour of the sparks",
}

function Pickup:start()
    local e = self.object
    self.home, self.yaw = self.home or e.local_pos, self.yaw or e.local_yaw
    self.time, self.size, self.k, self.off = rand(0, 6), e.scale, 1, self.off or 0
    if not self.taken then return end
    if self.back <= 0 then
        e:remove()
        return
    end
    self:hide()
end
function Pickup:hide()
    local e = self.object
    e.visible = false
    if e.power > 0 then self.power, e.power = e.power, 0 end
end
function Pickup:give(by)
    if self.heal > 0 then
        local got = require("skald/health").heal(by, self.heal)
        if got == 0 and self.score == "" and self.item == "" then return false end
    end
    if self.item ~= "" then
        local whose = require("skald/whose")
        if whose.as(whose.of(by), require("skald/bag").give, self.item, self.count) == 0 then return false end
    end
    if self.score ~= "" then require("skald/score").add(self.score, self.worth, by) end
    return true
end
function Pickup:sparkle()
    local pos, c = self.object.pos, self.color
    if self.sound ~= "" then audio:play(self.sound, { pos = pos }) end
    fx:burst({
        kind = "funke", pos = pos, count = 22, vel = UP * 1.6, spread = 2.4, size = 0.012, life = 0.5, gravity = 5,
        color = { c[1] * 6, c[2] * 6, c[3] * 6, 1 },
    })
end
function Pickup:wait_for_return(dt)
    if self.back <= 0 then return false end
    self.off -= dt
    if self.off > 0 then return false end
    local e = self.object
    self.taken, self.k, e.visible, e.local_pos = false, 0, true, self.home
    self.fly, self.fast = nil, nil
    if self.power then e.power, self.power = self.power, nil end
    return true
end
function Pickup:tick(dt)
    local e = self.object
    if self.taken and not self:wait_for_return(dt) then return end
    self.time += dt
    if self.k < 1 then
        self.k = math.min(self.k + dt * 3, 1)
        e.scale = self.size * smooth(self.k)
    end
    e.local_pos = self.home
    local home = e.pos
    if self.spin ~= 0 then e.local_yaw = self.yaw + self.time * self.spin end
    local p = who.near(home, true)
    local float = UP * math.sin(self.time * 2.1) * self.float
    if not p then
        e.pos = home + float
        return
    end
    local at = p.e.pos + UP * p.e.height * 0.5
    local far = vector.magnitude(at - (self.fly or home))
    if self.pull > 0 and (far < self.pull or self.fly) then
        self.fast = (self.fast or 2) + 26 * dt
        local from = self.fly or home
        self.fly = from + (at - from) * math.min(self.fast * dt / math.max(far, 0.01), 1)
    end
    e.pos = (self.fly or home) + float
    if not who.touches(p.e, self.fly or home, self.reach) or p.dead then return end
    if not self:give(p.e) or not e.alive then return end
    self:sparkle()
    self.taken, self.off = true, self.back
    self:hide()
    emit("picked", { who = e, by = p.e, name = e.name })
    if self.back <= 0 then e:remove() end
end

return Pickup

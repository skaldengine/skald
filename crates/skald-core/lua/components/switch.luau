local Switch = component({
    by = one_of("use", "weight", "shot"),
    on = false,
    text = "Use",
    hold = slider(0, 0, 60, "s"),
    once = false,
    reach = slider(0.7, 0, 5, "m"),
    press = v3(0, -0.05, 0),
    tilt = slider(0, -90, 90, "°"),
    glow = may("list"),
    sends = "",
    sound = "",
})
Switch.main = "by"
Switch.saves = { "on", "was", "home", "yaw" }
Switch.help = {
    "Button, lever or pressure plate: on or off",
    by = "use: by hand. weight: something stands on it. shot: something hits it",
    on = "Is it on? Scripts may change it while the game runs",
    text = "Text of the hint",
    hold = "Goes off again after this time, 0 stays on",
    once = "Can be switched on, but never off again",
    reach = "Size of a pressure plate",
    press = "Where a button moves when it is on",
    tilt = "How far a lever tips instead",
    glow = "Its glow when it is off and when it is on, for example { 0, 4 }",
    sends = "Event that it sends as well",
    sound = "Sound of switching",
}

function Switch:start()
    local e = self.object
    self.home, self.yaw = self.home or e.local_pos, self.yaw or e.local_yaw
    if self.was == nil then self.was = self.on end
    self.k, self.time = if self.on then 1 else 0, 0
    if self.by == "use" then
        local use = e:get("use") or e:add("use", { text = self.text })
        use.run = function(by) self:set(not self.on or self.hold > 0, by) end
    end
    if self.glow then e.glow = self.glow[if self.on then 2 else 1] end
    if self.on then self:place() end
end
function Switch:set(on, by)
    if on then self.time = 0 end
    if self.once and self.was then on = true end
    self.on = on
    if on == self.was then return end
    self.was = on
    local e = self.object
    if self.sound ~= "" then audio:play(self.sound, { pos = e.pos }) end
    local event = { who = e, on = on, by = by, name = e.name, path = e.path }
    emit("switched", event)
    if self.sends ~= "" then emit(self.sends, event) end
end
function Switch:toggle(by) self:set(not self.on, by) end
function Switch:shot(by)
    if self.by == "shot" then self:set(not self.on or self.hold > 0, by) end
end
function Switch:weighed()
    local at = self.object.pos
    for _, e in world:near(at, self.reach + 1.5) do
        if e == self.object or math.abs(e.pos.y - at.y) > 1 then continue end
        if dist(e.pos, at) < self.reach + e.radius * 0.5 then return e end
    end
    return nil
end
function Switch:tick(dt)
    self.time += dt
    if self.on ~= self.was then self:set(self.on) end
    if self.by == "weight" then
        local by = self:weighed()
        if by then self:set(true, by) elseif self.time > math.max(self.hold, 0.12) then self:set(false) end
    elseif self.on and self.hold > 0 and self.time > self.hold then
        self:set(false)
    end
    local want = if self.on then 1 else 0
    if self.k == want or not self.object.alive then return end
    self.k += clamp(want - self.k, -dt / 0.14, dt / 0.14)
    self:place()
end
function Switch:place()
    local e, k = self.object, smooth(self.k)
    if self.tilt ~= 0 then
        e:rotate_local(self.yaw, self.tilt * k, 0)
    else
        e.local_pos = self.home + self.press * k
    end
    if self.glow then e.glow = lerp(self.glow[1], self.glow[2], k) end
end

return Switch

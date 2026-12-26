local signals = require("skald/signals")
local turns = require("skald/component/turns")
local who = require("skald/who")

local Door = component({
    move = v3(),
    turn = 0,
    secs = 0.8,
    open = false,
    needs = may("list"),
    any = false,
    stay = false,
    use = "",
    key = "",
    locked = "Locked",
    near = slider(0, 0, 20, "m"),
    auto = slider(0, 0, 60, "s"),
    sound = "",
})
Door.main = "move"
Door.saves = { "open", "was", "k", "shut", "home", "yaw" }
Door.help = {
    "Door, gate or drawer: slides or turns between closed and open",
    move = "How far it slides when it opens",
    turn = "How many degrees it turns when it opens",
    secs = "How long opening takes",
    open = "Is it open? Scripts may change it while the game runs",
    needs = "Switches, triggers or signals that open it",
    any = "One of them is enough",
    stay = "Stays open, even if the switches go off again",
    use = "Text of the hint. With it a player opens the door by hand",
    key = "Item from the bag that is needed the first time",
    locked = "Text for a player without the key",
    near = "Opens for a player this close",
    auto = "Closes by itself after this time",
    sound = "Sound when it starts to move",
}

function Door:start()
    self.home, self.yaw = self.home or self.object.local_pos, self.yaw or self.object.local_yaw
    if self.shut == nil then self.shut = self.key ~= "" end
    if self.was == nil then self.was = self.open end
    self.k, self.time = self.k or (if self.open then 1 else 0), 0
    if self.use ~= "" then
        local use = self.object:get("use") or self.object:add("use", { text = self.use })
        use.run = function(by) self:try(by) end
    end
    if self.k > 0 then self:place() end
end
function Door:set(open) self.open = open end
function Door:toggle() self.open = not self.open end
function Door:try(by)
    if self.shut then
        if not require("skald/carry").has(by, self.key) then
            require("skald/board").note(tr("door.locked", nil, self.locked))
            return
        end
        self.shut = false
    end
    self:toggle()
end
function Door:place()
    local k = smooth(self.k)
    local d, r = self.move * k, math.rad(self.yaw)
    local c, s = math.cos(r), math.sin(r)
    self.object.local_pos = self.home + v3(d.x * c + d.z * s, d.y, d.z * c - d.x * s)
    if self.turn ~= 0 then self.object.local_yaw = self.yaw + self.turn * k end
end
function Door:tick(dt)
    if self.needs and #self.needs > 0 then
        local ready = signals.ready(self)
        if ready or not (self.stay and self.open) then self.open = ready end
    elseif self.near > 0 then
        local _, far = who.near(turns.home(self.object, self.home))
        self.open = far < self.near + (if self.open then 0.4 else 0)
    end
    self.time += dt
    if self.open and self.auto > 0 and self.time > self.auto and self.was then self.open = false end
    if self.open ~= self.was then
        self.was, self.time = self.open, 0
        if self.sound ~= "" then audio:play(self.sound, { pos = self.object.pos }) end
        emit("door_moved", { who = self.object, on = self.open })
    end
    local want = if self.open then 1 else 0
    if self.k == want or not self.object.alive then return end
    self.k += clamp(want - self.k, -dt / self.secs, dt / self.secs)
    self:place()
end

return Door

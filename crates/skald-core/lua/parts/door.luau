-- Tür, Tor, Gitter, Schublade: fährt oder dreht zwischen zu und offen
local P = require("skald/parts")
local who = require("skald/who")
local Door = {
    keys = {
        move = v3(), turn = 0, secs = 0.8, open = false, needs = {}, any = false, stay = false, use = "", key = "",
        locked = "Locked", near = 0, auto = 0, sound = "",
    },
}
function Door.new(e, o, p)
    if o.use ~= "" then
        P.add(e, "use", { text = o.use, run = function(by) p:touch(by) end })
    end
    return { on = o.open, k = if o.open then 1 else 0, locked = o.key ~= "", t = 0 }
end
function Door:set(on)
    if on == self.on then return end
    self.on, self.t = on, 0
    if self.o.sound ~= "" then audio:play(self.o.sound, { pos = self.e.pos }) end
    emit("door_moved", { who = self.e, on = on })
end
function Door:open() self:set(true) end
function Door:close() self:set(false) end
function Door:toggle() self:set(not self.on) end
-- Jemand steht davor und benutzt sie
function Door:touch(by)
    if self.locked then
        local bag = require("skald/bag")
        if not bag.has(self.o.key) then
            require("skald/board").note(tr("door.locked", nil, self.o.locked))
            return
        end
        self.locked = false
    end
    self:toggle()
end
function Door:place()
    if not self.e.alive then return end
    local k = smooth(self.k)
    local d, r = self.o.move * k, math.rad(self.yaw)
    local c, s = math.cos(r), math.sin(r)
    self.e.pos = self.home + v3(d.x * c + d.z * s, d.y, d.z * c - d.x * s)
    if self.o.turn ~= 0 then self.e.yaw = self.yaw + self.o.turn * k end
end
function Door:tick(dt)
    local o = self.o
    if #o.needs > 0 then
        local ready = P.ready(self)
        if ready or not (o.stay and self.on) then self:set(ready) end
    elseif o.near > 0 then
        local _, far = who.near(self.home)
        self:set(far < o.near + (if self.on then 0.4 else 0))
    end
    self.t += dt
    if self.on and o.auto > 0 and self.t > o.auto then self:set(false) end
    local want = if self.on then 1 else 0
    if self.k == want then return end
    self.k += clamp(want - self.k, -dt / o.secs, dt / o.secs)
    self:place()
end
function Door:state() return { on = self.on, k = self.k, locked = self.locked } end
function Door:restore(s)
    self.on, self.k, self.locked = s.on, s.k, s.locked
    self:place()
end
return Door

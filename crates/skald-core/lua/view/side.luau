-- Von der Seite. Blickt voraus und lässt kleine Sprünge das Bild nicht mitreißen.
local V = {
    keys = { dist = 14, height = 1.6, fov = 40, axis = "x", ahead = 2.2, calm = 1.2, pitch = 6, area = false },
}

function V:start()
    local a = self.o.axis
    if a ~= "x" and a ~= "z" then error(`the view 'side' has axis = "{a}", use "x" or "z"`, 0) end
    self.yaw = if a == "x" then 0 else 90 -- rechts im Bild ist +x oder −z
    self.lead = 0
end
-- Höhe: folgt erst am Boden oder wenn der Sprung das Band verlässt
local function level(self, mid, one, dt)
    local y = self.high or mid.y
    if math.abs(y - mid.y) > 12 then return mid.y end
    if not one or one.grounded then return damp(y, mid.y, 5, dt) end
    if mid.y > y + self.o.calm then return damp(y, mid.y - self.o.calm, 9, dt) end
    return if mid.y < y then damp(y, mid.y, 12, dt) else y
end
function V:tick(dt)
    local o = self.o
    local mid, wide = self:center(o.height)
    local l, right = self:list(), self:right()
    local one = if #l == 1 then l[1] else nil
    local fast = if one then vector.dot(one.vel, right) else 0
    if math.abs(fast) > 0.8 or not one then
        self.lead = damp(self.lead, clamp(fast * 0.55, -1, 1) * o.ahead, 2.2, dt)
    end
    self.high = level(self, mid, one, dt)
    local p = mid + right * self.lead
    p = v3(p.x, self.high, p.z)
    if o.area then
        local at = vector.dot(p, right)
        p += right * (clamp(at, o.area[1], o.area[2]) - at)
    end
    local s = self:ease(p, 8, 30, dt)
    self.wide = damp(self.wide or wide, wide, 3, dt)
    local far = self.dist + self.wide * 0.9
    self:put(s - self.aim(self.yaw, o.pitch) * far, s, o.fov, 0, dt)
    if self.cam then
        self.cam.focus, self.cam.see_through = far, far - 1.5
    end
end
return V

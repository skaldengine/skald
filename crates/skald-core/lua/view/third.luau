-- Hinter der Figur. "shoulder" ist dieselbe Ansicht näher daran, mit Zielen.
local V = {
    keys = {
        dist = 4.2, height = 1.45, side = 0.35, fov = 52, pitch = 12, low = -25, high = 62, zoom = { 2, 7 },
        aim = false,
    },
    more = { shoulder = { dist = 2.4, side = 0.6, zoom = { 1.6, 4 }, aim = { dist = 1.3, fov = 38 } } },
}
function V:start()
    self.aimed = 0
    self:face()
end
function V:tick(dt, input)
    local o = self.o
    self:look(input, dt)
    self.dist = self:zooms(input, self.dist, 0.9)
    local mid, wide = self:center(o.height)
    self.aimed = damp(self.aimed, if self.aiming and o.aim then 1 else 0, 14, dt)
    local want, fov = self.dist + wide * 0.8, o.fov
    if o.aim then
        want, fov = lerp(want, o.aim.dist or want, self.aimed), lerp(fov, o.aim.fov or fov, self.aimed)
    end
    self.fov = fov
    local dir = self.aim(self.yaw - self.kick_side, self.pitch - self.kick_up)
    local right, side = self:right(), o.side
    -- An einer Wand neben der Figur rückt die Schulter heran
    local hit = side ~= 0 and world:ray(mid, right * math.sign(side), math.abs(side) + 0.25)
    if hit then side = math.sign(side) * math.max(hit.dist - 0.25, 0) end
    local s = self:ease(mid, 14, 6, dt) + right * side
    local pos = s - dir * self:free(s, -dir, want, dt)
    local floor = world:ground(pos.x, pos.z) + 0.25
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    self.dir = dir
    self:put(pos, s + dir * 3, fov, 0, dt)
    if self.cam then
        local far = vector.magnitude(mid - pos)
        self.cam.focus, self.cam.see_through = far, far
    end
end
return V

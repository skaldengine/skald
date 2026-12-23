-- Über allem, ohne Figur: für Strategie und Aufbau. Bewegt sich mit den Tasten, am Rand des Bildes und mit dem Rad.
local V = {
    keys = {
        at = v3(), dist = 40, pitch = 55, zoom = { 8, 90 }, speed = 1, edge = 14, area = false, turn = true, fov = 36,
    },
}
function V:start()
    self.at, self.want = self.o.at, self.dist
end
-- Zu einem Ort oder Ding, mit `now` ohne Fahrt
function V:go(to, now)
    self.to = if type(to) == "vector" then to else to.pos
    if now then
        self.at, self.to = self.to, nil
        self:cut()
    end
end
local function steer(self, input, dt)
    local o = self.o
    local x, y, px, py = input.x, input.y, input.pointer_x, input.pointer_y
    if px and o.edge > 0 and not input.pad then
        if px < o.edge then x -= 1 elseif px > ui.width - o.edge then x += 1 end
        if py < o.edge then y += 1 elseif py > 1080 - o.edge then y -= 1 end
    end
    if x ~= 0 or y ~= 0 then self.to = nil end
    -- Weiter oben geht es schneller
    self.at += self:way(x, y) * self.dist * 0.95 * o.speed * dt
    self.want = self:zooms(input, self.want, 0.86)
    if o.turn then self.yaw -= input.look_x end
end
function V:tick(dt, input)
    local o, a = self.o, self.o.area
    if input then steer(self, input, dt) end
    if self.to then
        self.at += flat(self.to - self.at) * (1 - math.exp(-6 * dt))
        if dist(self.at, self.to) < 0.1 then self.to = nil end
    end
    if a then self.at = v3(clamp(self.at.x, a[1], a[3]), self.at.y, clamp(self.at.z, a[2], a[4])) end
    self.dist = damp(self.dist, self.want, 9, dt)
    local s = self:ease(v3(self.at.x, world:ground(self.at.x, self.at.z), self.at.z), 14, 5, dt)
    -- Nah am Boden flacher, das zeigt mehr
    local high = clamp((self.dist - o.zoom[1]) / math.max(o.zoom[2] - o.zoom[1], 1), 0, 1)
    self:put(s - self.aim(self.yaw, self.pitch - (1 - high) * 10) * self.dist, s, o.fov, 0, dt)
    if self.cam then self.cam.focus = self.dist end
end
return V

-- Durch die Augen. Der eigene Körper fehlt im Bild, sein Schatten und sein Spiegelbild nicht.
local V = { keys = { height = 0.93, fov = 74, bob = 1, lean = 0.35, low = -85, high = 85, pitch = 0, rush = 5 } }

function V:start()
    self.step, self.beat, self.tilt, self.leaned, self.dip = 0, 0, 0, 0, 0
    self.lean, self.side = 0, 0 -- −1 bis 1: um die Ecke sehen, an einer Wand laufen
    self.low = 1
    self:face()
end
-- Um die Ecke lehnen, soweit Platz ist
local function lean(self, eye, right, dt)
    self.leaned = damp(self.leaned, self.lean, 10, dt)
    if math.abs(self.leaned) < 0.01 then return eye end
    local to, far = right * math.sign(self.leaned), math.abs(self.leaned) * self.o.lean
    local hit = world:ray(eye, to, far + 0.2)
    if hit then far = clamp(hit.dist - 0.2, 0, far) end
    return eye + to * far - UP * far * 0.12
end
function V:tick(dt, input)
    local e, o = self.target, self.o
    if not e or not e.alive then return end
    self:look(input, dt)
    if self.cam and self.hidden ~= e then
        self:stop()
        self.cam:hide(e)
        self.hidden = e
    end
    self.low = damp(self.low, e.low, 14, dt)
    local fast = vector.magnitude(flat(e.vel))
    -- Schritte: hoch und runter, halb so oft zur Seite
    if e.grounded then self.step += fast * dt * 2.1 end
    self.beat = damp(self.beat, if e.grounded then clamp(fast / 6, 0, 1) else 0, 8, dt) * o.bob
    local up, side = math.sin(self.step * 2) * 0.028 * self.beat, math.sin(self.step) * 0.022 * self.beat
    -- Beim Aufkommen gibt der Blick nach
    if e.grounded and self.fell then
        self.dip, self.fell = math.min(self.fell * 0.018, 0.22), nil
    elseif not e.grounded and e.jump < -2 then
        self.fell = -e.jump
    end
    self.dip = damp(self.dip, 0, 9, dt)
    local right = self:right()
    local eye = e.smooth_pos + UP * (o.height * e.height * self.low + up - self.dip) + right * side
    eye = lean(self, eye, right, dt)
    self.tilt = damp(self.tilt, self.side * -9 + self.leaned * 6, 9, dt)
    local dir = self.aim(self.yaw - self.kick_side, clamp(self.pitch - self.kick_up, -89, 89))
    -- `zoom`: Öffnung beim Zielen, wer schnell ist, sieht weiter
    self.fov = damp(self.fov, self.zoom or o.fov + clamp(fast - 5, 0, 6) / 6 * o.rush, 9, dt)
    self.eye, self.dir = eye, dir
    self:put(eye, eye + dir * 4, self.fov, self.tilt, dt)
end
function V:stop()
    if self.hidden and self.cam then self.cam:hide(self.hidden, false) end
    self.hidden = nil
end
return V

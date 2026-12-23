-- Von oben. Lehnt sich ein wenig dorthin, wohin gezielt wird.
local V = {
    keys = { dist = 17, pitch = 60, fov = 40, height = 0.8, ahead = 0.18, turn = false, zoom = { 10, 26 } },
}
function V:start() self.lead = v3() end
-- `point`: worauf die Figur zielt, sagt skald/player
function V:tick(dt, input)
    local o = self.o
    if input and o.turn then self.yaw -= input.look_x end
    self.dist = self:zooms(input, self.dist, 0.9)
    local mid, wide = self:center(o.height)
    local want = v3()
    if self.point then
        want = flat(self.point - mid) * o.ahead
        local far, most = vector.magnitude(want), self.dist * 0.22
        if far > most then want = want * (most / far) end
    end
    self.lead += (want - self.lead) * (1 - math.exp(-5 * dt))
    local s = self:ease(mid + self.lead, 9, 4, dt)
    local dir = self.aim(self.yaw - self.kick_side, self.pitch - self.kick_up)
    -- Alle im Bild: weiter weg, wenn sie auseinanderlaufen
    self.wide = damp(self.wide or wide, wide, 3, dt)
    local far = self.dist + self.wide * 1.1
    self:put(s - dir * far, s, o.fov, 0, dt)
    if self.cam then
        self.cam.focus, self.cam.see_through = far, far - 1
    end
end
return V

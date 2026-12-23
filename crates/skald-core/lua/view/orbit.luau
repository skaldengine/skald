-- Rund um einen Ort oder ein Ding: zum Ansehen, für Rätsel, Auswahl und Titelbilder.
local V = {
    keys = {
        at = v3(), dist = 6, zoom = { 2, 14 }, low = -10, high = 80, pitch = 25, idle = 0, fov = 40, drag = "attack",
    },
}
function V:start()
    self.still, self.want = 0, self.dist
end
local function steer(self, input)
    local o, x, y = self.o, input.look_x, input.look_y
    -- Mit sichtbarem Zeiger dreht nur, wer zieht
    local px, py = input.pointer_x, input.pointer_y
    if px and o.drag ~= "" and input:down(o.drag) then
        if self.px then
            x, y = (px - self.px) * 0.25, (py - self.py) * 0.25
        end
        self.px, self.py = px, py
    else
        self.px = nil
    end
    if x ~= 0 or y ~= 0 then self.still = 0 end
    self.yaw -= x
    self.pitch = clamp(self.pitch + y, o.low, o.high)
    self.want = self:zooms(input, self.want, 0.88)
end
function V:tick(dt, input)
    local o = self.o
    self.still += dt
    if input then steer(self, input) end
    if self.still > 2 then self.yaw += o.idle * dt end
    self.dist = damp(self.dist, self.want, 9, dt)
    local s = self:ease(if self.target then self:center(o.height) else o.at, 10, 10, dt)
    local dir = self.aim(self.yaw, self.pitch)
    self:put(s - dir * self:free(s, -dir, self.dist, dt), s, o.fov, 0, dt)
    if self.cam then self.cam.focus = self.dist end
end
return V

local signals = require("skald/signals")

local Mover = component({
    path = need("list"),
    speed = slider(2, 0, 50, "m/s"),
    secs = 0,
    wait = slider(1, 0, 60, "s"),
    loop = false,
    soft = true,
    needs = may("list"),
    any = false,
    begin = 0,
    face = false,
})
Mover.main = "path"
Mover.saves = { "time", "home", "yaw" }
Mover.help = {
    "Drives along a path: a lift, a platform, a patrol. Whoever stands on it rides along",
    path = "Points, measured from where it stands, for example { { 0, 0, 0 }, { 0, 4, 0 } }",
    speed = "How fast it drives",
    secs = "Time for the whole path instead of a speed",
    wait = "How long it waits at every point",
    loop = "From the last point straight to the first, instead of back the same way",
    soft = "Starts and stops gently",
    needs = "Switches, triggers or signals that make it drive",
    any = "One of them is enough",
    begin = "Begins as if this many seconds had passed",
    face = "Looks where it drives",
}

function Mover:start()
    local e = self.object
    if #self.path < 2 then
        error("mover.path needs at least two points, for example { { 0, 0, 0 }, { 0, 4, 0 } }", 0)
    end
    self.home, self.yaw = self.home or e.local_pos, self.yaw or e.local_yaw
    self.time = self.time or self.begin
    local r = math.rad(self.yaw)
    local c, s, way = math.cos(r), math.sin(r), {}
    for i, q in self.path do
        if type(q) == "table" then q = v3(q[1], q[2], q[3]) end
        way[i] = v3(q.x * c + q.z * s, q.y, q.z * c - q.x * s)
    end
    if not self.loop then
        for i = #way - 1, 2, -1 do
            table.insert(way, way[i])
        end
    end
    self:measure(way)
end
function Mover:measure(way)
    local legs, whole = {}, 0
    for i, a in way do
        local b = way[i % #way + 1]
        legs[i] = { a = a, b = b, len = vector.magnitude(b - a) }
        whole += legs[i].len
    end
    local speed = if self.secs > 0 then whole / (if self.loop then 1 else 2) / self.secs else self.speed
    self.legs, self.round = legs, 0
    for _, leg in legs do
        leg.secs = math.max(leg.len / speed, 1e-3)
        self.round += leg.secs + self.wait
    end
end
function Mover:at(time)
    time %= self.round
    for _, leg in self.legs do
        local on = time - self.wait
        if on < leg.secs then
            local k = clamp(on / leg.secs, 0, 1)
            return leg.a + (leg.b - leg.a) * (if self.soft then smooth(k) else k), leg
        end
        time = on - leg.secs
    end
    return self.legs[1].a, self.legs[1]
end
function Mover:tick(dt)
    if signals.ready(self) then self.time += dt end
    local pos, leg = self:at(self.time)
    self.object.local_pos = self.home + pos
    if self.face and leg.len > 0.01 then turn(self.object, yaw_to(leg.a, leg.b), 220, dt) end
end

return Mover

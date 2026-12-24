-- Fliegen: Knüppel, Gashebel, Klappen, Räder, eine Kamera dahinter und Anzeigen für ein Ding mit `plane = { … }`.
--   local fly = require("skald/fly")
--   local me = fly.seat(world:find("plane"), { wheels = world:vehicle("gear") })
--   function tick(dt) me:drive(dt) me:look(dt) end      -- und me:hud() in draw()
local F = {}
local Seat = {}
Seat.__index = Seat
local OPTIONS = { input = input, cam = cam, pane = 1, invert = false, wheels = false, back = 13, up = 3.2, fov = 52 }

local known = {}
local function has(name)
    if known[name] == nil then known[name] = (pcall(input.down, input, name)) end
    return known[name]
end

function F.seat(e, o)
    if not (e and e.flight) then error("fly.seat needs an entity with `plane = { … }`", 2) end
    local s = table.clone(OPTIONS)
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`fly.seat has no option '{k}', see planes.md`, 2) end
        s[k] = v
    end
    s.e, s.device, s.input = e, s.input, nil
    s.stick, s.lever, s.flaps, s.now = v3(), math.max(e.flight.throttle, 0), e.flight.flaps, {}
    return setmetatable(s, Seat)
end

-- Knüppel, Seitenruder und Hebel eines Geräts auf das Flugzeug geben
function Seat:drive(dt)
    local e, own = self.e, self.device
    local f = e.alive and e.flight
    if not f then return end
    local function pull(name) return if has(name) then own:value(name) else 0 end
    -- Nach vorn drücken senkt die Nase. Mit `invert` hebt sie sie
    local want = v3(clamp(own.x, -1, 1), clamp(own.y, -1, 1) * (if self.invert then 1 else -1), 0)
    want = v3(want.x, want.y, clamp(pull("rudder_right") - pull("rudder_left"), -1, 1))
    self.stick = self.stick + (want - self.stick) * (1 - math.exp(-(if own.pad then 18 else 7) * dt))
    -- Ohne eigene Handlungen: `sprint` schiebt den Hebel vor, `jump` zieht ihn zurück
    local more, less = pull("throttle"), pull("brake")
    if not has("throttle") then more = own:value("sprint") end
    if not has("brake") then less = own:value("jump") end
    self.lever = clamp(self.lever + (more - less) * dt * 0.7, 0, 1)
    if has("flaps") and own:pressed("flaps") then self.flaps = (math.floor(self.flaps * 2 + 0.5) + 1) % 3 / 2 end
    local stop = less > 0.3 and self.lever <= 0
    e:fly({
        -- Am Boden bremst auch der Schub
        throttle = if stop and f.grounded then -0.3 * less else self.lever,
        pitch = self.stick.y,
        roll = self.stick.x,
        yaw = self.stick.z,
        flaps = self.flaps,
    })
    local w = self.wheels
    if w and w.alive then
        -- Am Boden lenkt auch, wer rollen will
        w.steer = clamp(self.stick.z + self.stick.x, -1, 1)
        w.brake = if stop then less else 0
    end
end

-- Die Kamera kommt erst nach dem Schritt an ihren Platz, wenn das Flugzeug dort ist, wo das Bild es zeigt
local wants = {}
local function follow(s, dt)
    local e, now, eye = s.e, s.now, s.cam
    local f, p = e.forward, e.pos
    if not now.dir then
        now.dir, now.look, now.idle = f, 0, 0
        eye:cut()
    end
    local dir = now.dir + (f - now.dir) * (1 - math.exp(-3.5 * dt))
    now.dir = if vector.magnitude(dir) > 0.05 then vector.normalize(dir) else f
    local turned = s.device.look_x
    if turned ~= 0 then
        now.look, now.idle = clamp(now.look - turned, -170, 170), 0
    else
        now.idle += dt
        if now.idle > 0.8 then now.look = damp(now.look, 0, 4, dt) end
    end
    -- Senkrecht nach oben gibt es kein Links und Rechts: So steil sieht sie nie
    local d = v3(now.dir.x, clamp(now.dir.y, -0.85, 0.85), now.dir.z)
    if math.abs(d.x) + math.abs(d.z) < 0.02 then d = v3(0, d.y, -1) end
    local a = math.rad(now.look)
    local c, n = math.cos(a), math.sin(a)
    d = vector.normalize(v3(d.x * c + d.z * n, d.y, d.z * c - d.x * n))
    local fast = clamp(e.flight.speed / 90, 0, 1)
    local pos = p - d * s.back * (1 + 0.25 * fast) + UP * s.up
    local floor = world:ground(pos.x, pos.z) + 1
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    eye.pos, eye.target = pos, p + d * 12 + UP * 0.8
    eye.fov = s.fov + 12 * fast
    eye.roll = math.deg(math.asin(clamp(e.right.y, -1, 1))) * -0.35
    eye.focus = s.back
end
on_draw(function()
    for s, dt in wants do
        if s.e.alive and s.e.flight then follow(s, dt) end
    end
    table.clear(wants)
end, -100)
function Seat:look(dt) wants[self] = dt end
function Seat:cut() self.now = {} end
-- Ein anderes Bild, wenn jemand dazukam oder ging. Das ruft `skald/players`
function Seat:place(n, view)
    self.pane, self.cam = n, view
    self:cut()
end

local WHITE, DIM, RED = { 1, 1, 1, 0.95 }, { 1, 1, 1, 0.45 }, { 1, 0.24, 0.16, 1 }
function Seat:hud()
    local f = self.e.alive and self.e.flight
    if not f then return end
    local hud = require("skald/drive/hud")
    hud.pane(self.pane, function(wide, high)
        local p, x, y = self.e.pos, wide / 2, high - 90
        local above = math.max(p.y - world:ground(p.x, p.z), 0)
        local function item(at, value, name, color)
            hud.say(at, y, value, { size = 44, align = 0.5, color = color or WHITE })
            hud.say(at, y + 26, name, { size = 16, align = 0.5, color = DIM })
        end
        item(x - 220, string.format("%d", f.speed * 3.6 + 0.5), "km/h", if f.stalled then RED else nil)
        item(x, string.format("%d", above + 0.5), "m")
        item(x + 220, string.format("%.1f", f.load), "g")
        ui:rect(x - 300, y + 40, 600, 4, { 1, 1, 1, 0.18 })
        ui:rect(x - 300, y + 40, 600 * math.max(f.throttle, 0), 4, WHITE)
        if f.stalled and time.now % 0.4 < 0.25 then
            hud.say(x, y - 90, "STALL", { size = 34, align = 0.5, color = RED, weight = 0.08 })
        end
    end)
end
return F

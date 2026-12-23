-- Fahren: Eingabe mit Tasten oder Controller, Vibration, Kamera und Anzeigen. Wer allein spielt, ruft drive.input,
-- drive.camera und drive.hud. Teilen sich mehrere den Bildschirm oder das Netz, hat jeder einen Platz: drive.seat.
local camera = require("skald/drive/camera")
local D = { view = "chase", curve = 1.7, dead = 0.06, rumbles = 1, device = input, cam = cam, now = {} }
D.views = camera.views

-- Handlungen, die ein Spiel haben kann oder nicht
local known = {}
local function has(name)
    if known[name] == nil then known[name] = (pcall(input.down, input, name)) end
    return known[name]
end

local feel = setmetatable({}, { __mode = "k" })
local function of(car)
    local s = feel[car.entity]
    if not s then
        s = { steer = 0, gas = 0, brake = 0 }
        feel[car.entity] = s
    end
    return s
end
-- Tasten sind ganz oder gar nicht: Der Wert wandert dorthin, schneller zurück als hin
local function ease(now, want, up, down, dt)
    local k = if math.abs(want) > math.abs(now) and want * now >= 0 then up else down
    return now + clamp(want - now, -k * dt, k * dt)
end

-- Vibration: links grob für Stöße und Kerbs, rechts fein für Reifen und Motor
local function rumble(device, car, dt)
    if not device or not device.pad or D.rumbles <= 0 then return end
    local s = of(car)
    s.since = (s.since or 0) + (dt or 1 / 60)
    if s.since < 0.05 then return end
    s.since = 0
    local kick = clamp((car.kick - 0.25) * 0.5, 0, 0.8)
    local slip = clamp((car.slip - 0.92) * 0.8, 0, 0.6) * clamp(car.speed / 8, 0, 1)
    local strong = math.max(car.bang, kick, car.abs_works * 0.3)
    local weak = math.max(slip, clamp(car.rpm / car.limit - 0.9, 0, 0.1) * 2, car.bang * 0.6)
    if strong > 0.03 or weak > 0.03 then device:rumble(strong * D.rumbles, weak * D.rumbles, 0.09) end
end
local function next_view(seat)
    local i = table.find(D.views, seat.view) or 0
    seat.view = D.views[i % #D.views + 1]
end

-- Eingabe eines Geräts auf die Pedale geben
local function steer_car(seat, car, dt)
    local own, s = seat.device, of(car)
    local function pull(name) return if has(name) then own:value(name) else 0 end
    local function pressed(name) return has(name) and own:pressed(name) end
    local steer = own.x
    if has("steer_left") then steer += pull("steer_right") - pull("steer_left") end
    steer = clamp(steer, -1, 1)
    local gas, brake = pull("throttle"), pull("brake")
    if not has("throttle") then gas = math.max(own.y, 0) end
    if not has("brake") then brake = math.max(-own.y, 0) end
    if own.pad then
        -- Stick: kleine Wege fein, große ganz
        local a = math.max(math.abs(steer) - D.dead, 0) / (1 - D.dead)
        local want = math.sign(steer) * a ^ D.curve
        s.steer = damp(s.steer, want, 22, dt)
        s.gas, s.brake = gas, brake
    else
        -- Je schneller, desto ruhiger wandert die Lenkung
        local calm = 1 / (1 + math.max(car.speed, 0) / 38)
        s.steer = ease(s.steer, steer, 1.4 + 3.2 * calm, 3.2 + 3.5 * calm, dt)
        s.gas = ease(s.gas, gas, 4.5, 8, dt)
        s.brake = ease(s.brake, brake, 4.5, 9, dt)
    end
    car.steer, car.throttle, car.brake = s.steer, s.gas, s.brake
    car.handbrake = if has("handbrake") then pull("handbrake") elseif own:down("jump") then 1 else 0
    if pressed("shift_up") then car:shift(1) end
    if pressed("shift_down") then car:shift(-1) end
    if pressed("reset") then car:reset() end
    if pressed("camera") then next_view(seat) end
end

-- Gestellt wird die Kamera erst nach dem Schritt, wenn das Auto dort ist, wo das Bild es zeigt
local wants = {}
on_draw(function()
    if camera.film then camera.film() end
    for seat, w in if camera.film then {} else wants do
        if w.car.entity.alive then camera.step(seat, w.car, w.dt) end
    end
    table.clear(wants)
end, -100)

-- Der eine Spieler vor dem einen Bildschirm
function D.input(car, dt)
    steer_car(D, car, dt)
    rumble(input, car, dt)
end
function D.rumble(car, dt) rumble(input, car, dt) end
function D.camera(car, dt) wants[D] = { car = car, dt = dt } end
function D.cut() camera.cut(D) end
function D.next_view() next_view(D) end
function D.hud(car, o)
    if not camera.film then require("skald/drive/hud").draw(car, o) end
end

-- Ein Platz: ein Mensch mit eigenem Gerät, eigener Kamera und eigenem Teil des Bildschirms
local Seat = {}
Seat.__index = Seat
local OPTIONS = { input = input, rumble = true, cam = cam, view = "chase", pane = 1 }

function D.seat(e, o)
    if not (e and e.car) then error("drive.seat needs an entity that is a car", 2) end
    local s = table.clone(OPTIONS)
    for k, v in o or {} do
        if OPTIONS[k] == nil then error(`drive.seat has no option '{k}', see racing.md`, 2) end
        s[k] = v
    end
    -- Wer durch das Netz kommt, hat hier kein Gerät, das zittern könnte
    local shaker = if s.rumble == true then s.input else s.rumble
    return setmetatable({
        e = e, device = s.input, shaker = shaker, cam = s.cam, view = s.view, pane = s.pane, now = {},
    }, Seat)
end
-- Lenken und Gas geben. Fährt der Computer das Auto, bleibt nur die Wahl der Kamera
function Seat:drive(dt)
    local car = self.e.alive and self.e.car
    if not car then return end
    if car.driver then
        if has("camera") and self.device:pressed("camera") then next_view(self) end
        return
    end
    steer_car(self, car, dt)
    rumble(self.shaker, car, dt)
end
function Seat:look(dt)
    if self.e.alive then wants[self] = { car = self.e.car, dt = dt } end
end
function Seat:cut() camera.cut(self) end
function Seat:hud(o)
    if not self.e.alive or camera.film then return end
    local hud = require("skald/drive/hud")
    hud.pane(self.pane, function(wide, high)
        hud.draw(self.e.car, o, wide, high)
    end)
end
-- Ein anderes Bild, wenn jemand dazukam oder ging. Das ruft `skald/players`
function Seat:place(n, view)
    camera.sit(self, nil)
    self.pane, self.cam = n, view
    camera.cut(self)
end
function Seat:remove()
    if self.e.alive then camera.sit(self, nil) end
end
return D

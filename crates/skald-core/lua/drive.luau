-- Fahren: Eingabe mit Tasten oder Controller, Vibration, Kamera und Anzeigen. Wer allein spielt, ruft drive.input,
-- drive.camera und drive.hud. Teilen sich mehrere den Bildschirm oder das Netz, hat jeder einen Platz: drive.seat.
local camera = require("skald/drive/camera")
local D = {
    view = "chase", curve = 1.7, dead = 0.06, rumbles = 1, device = input, cam = cam, now = {},
    -- Rückspiegel im Cockpit: true oder { views, x, y, w, h }
    mirror = false,
}
D.views = camera.views

-- Handlungen, die ein Spiel haben kann oder nicht
local known = {}
local function has(name)
    if known[name] == nil then known[name] = (pcall(input.down, input, name)) end
    return known[name]
end

-- Tasten sind ganz oder gar nicht: Der Wert wandert dorthin, schneller zurück als hin
local function ease(now, want, up, down, dt)
    local k = if math.abs(want) > math.abs(now) and want * now >= 0 then up else down
    return now + clamp(want - now, -k * dt, k * dt)
end

local shaken = setmetatable({}, { __mode = "k" })
-- Vibration: links grob für Stöße und Kerbs, rechts fein für Reifen und Motor
local function rumble(device, car, dt)
    if not device or not device.pad or D.rumbles <= 0 then return end
    local since = (shaken[car.entity] or 0) + (dt or 1 / 60)
    shaken[car.entity] = if since < 0.05 then since else 0
    if since < 0.05 then return end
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

-- Eingabe eines Geräts auf die Pedale geben. Was von der letzten übrig ist, steht nur im Auto selbst: So kommt dasselbe
-- heraus, wenn das Netz ein paar Eingaben noch einmal rechnet
local function pedals(own, car, dt)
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
        car.steer = damp(car.steer, want, 22, dt)
        car.throttle, car.brake = gas, brake
    else
        -- Je schneller, desto ruhiger wandert die Lenkung
        local calm = 1 / (1 + math.max(car.speed, 0) / 38)
        car.steer = ease(car.steer, steer, 1.4 + 3.2 * calm, 3.2 + 3.5 * calm, dt)
        car.throttle = ease(car.throttle, gas, 4.5, 8, dt)
        car.brake = ease(car.brake, brake, 4.5, 9, dt)
    end
    car.handbrake = if has("handbrake") then pull("handbrake") elseif own:down("jump") then 1 else 0
    if pressed("shift_up") then car:shift(1) end
    if pressed("shift_down") then car:shift(-1) end
    -- Auf der Aufstellung und an der Box bleibt es, wo es steht
    if pressed("reset") and not car.held then car:reset() end
end
local function watch(seat)
    if has("camera") and seat.device:pressed("camera") then next_view(seat) end
end
local function steer_car(seat, car, dt)
    pedals(seat.device, car, dt)
    watch(seat)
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

-- Nur die Pedale, für `net.move` in einem Netzspiel mit Server
function D.pedals(car, device, dt) pedals(device, car, dt) end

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

-- Instrumente im Auto, und was es dem Menschen abnimmt
function D.dash(car, o)
    if not camera.film then require("skald/drive/dash")(D, car, o) end
end
D.aids = require("skald/drive/aids")

-- Ein Platz: ein Mensch mit eigenem Gerät, eigener Kamera und eigenem Teil des Bildschirms
local Seat = {}
Seat.__index = Seat
local OPTIONS = { input = input, rumble = true, cam = cam, view = "chase", pane = 1, steer = true, mirror = false }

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
        e = e, device = s.input, shaker = shaker, cam = s.cam, view = s.view, pane = s.pane, steer = s.steer, now = {},
        mirror = s.mirror,
    }, Seat)
end
-- Lenken und Gas geben. Fährt der Computer das Auto, bleibt nur die Wahl der Kamera
function Seat:drive(dt)
    local car = self.e.alive and self.e.car
    if not car then return end
    if car.driver then return watch(self) end
    -- Lenkt schon `net.move`, bleibt hier nur, was man dabei sieht und spürt
    if self.steer then steer_car(self, car, dt) else watch(self) end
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
function Seat:dash(o)
    if not self.e.alive or camera.film then return end
    local at = table.clone(o or {})
    at.view = self.pane
    require("skald/drive/dash")(self, self.e.car, at)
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

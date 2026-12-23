-- Fahren: Eingabe mit Tasten oder Controller, Vibration, Kamera und Anzeigen.
local camera = require("skald/drive/camera")
local D = { view = "chase", curve = 1.7, dead = 0.06, rumbles = 1 }
D.views = camera.views

-- Handlungen, die ein Spiel haben kann oder nicht
local known = {}
local function has(name)
    if known[name] == nil then known[name] = (pcall(input.down, input, name)) end
    return known[name]
end
local function pull(name)
    return if has(name) then input:value(name) else 0
end
local function pressed(name)
    return has(name) and input:pressed(name)
end

local feel = setmetatable({}, { __mode = "k" })
local function of(car)
    local s = feel[car.entity]
    if not s then
        s = { steer = 0, gas = 0, brake = 0, shake = 0 }
        feel[car.entity] = s
    end
    return s
end
-- Tasten sind ganz oder gar nicht: Der Wert wandert dorthin, schneller zurück als hin
local function ease(now, want, up, down, dt)
    local k = if math.abs(want) > math.abs(now) and want * now >= 0 then up else down
    return now + clamp(want - now, -k * dt, k * dt)
end

-- Eingabe auf die Pedale geben. `off = true`: Der Spieler hat das Auto gerade nicht
function D.input(car, dt)
    local s = of(car)
    local steer = input.x
    if has("steer_left") then steer += pull("steer_right") - pull("steer_left") end
    steer = clamp(steer, -1, 1)
    local gas, brake = pull("throttle"), pull("brake")
    if not has("throttle") then gas = math.max(input.y, 0) end
    if not has("brake") then brake = math.max(-input.y, 0) end
    if input.pad then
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
    car.handbrake = if has("handbrake") then pull("handbrake") elseif input:down("jump") then 1 else 0
    if pressed("shift_up") then car:shift(1) end
    if pressed("shift_down") then car:shift(-1) end
    if pressed("reset") then car:reset() end
    if pressed("camera") then D.next_view() end
    D.rumble(car, dt)
end

-- Vibration: links grob für Stöße und Kerbs, rechts fein für Reifen und Motor
function D.rumble(car, dt)
    if not input.pad or D.rumbles <= 0 then return end
    local s = of(car)
    s.since = (s.since or 0) + (dt or 1 / 60)
    if s.since < 0.05 then return end
    s.since = 0
    local kick = clamp((car.kick - 0.25) * 0.5, 0, 0.8)
    local slip = clamp((car.slip - 0.92) * 0.8, 0, 0.6) * clamp(car.speed / 8, 0, 1)
    local strong = math.max(car.bang, kick, car.abs_works * 0.3)
    local weak = math.max(slip, clamp(car.rpm / car.limit - 0.9, 0, 0.1) * 2, car.bang * 0.6)
    if strong > 0.03 or weak > 0.03 then input:rumble(strong * D.rumbles, weak * D.rumbles, 0.09) end
end

function D.next_view()
    local i = table.find(D.views, D.view) or 0
    D.view = D.views[i % #D.views + 1]
end
-- Gestellt wird sie erst nach dem Schritt, wenn das Auto dort ist, wo das Bild es zeigt
local want
function D.camera(car, dt)
    want = { car = car, dt = dt }
end
on_draw(function()
    if want and want.car.entity.alive then camera.step(want.car, D.view, want.dt) end
    want = nil
end, -100)
D.cut = camera.cut

function D.hud(car, o)
    require("skald/drive/hud").draw(car, o)
end
return D

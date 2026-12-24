-- Kamera von oben für Städte, Herden und Armeen: schieben, drehen, zum Zeiger zoomen, jemandem folgen, mit einem
-- Kasten auswählen, Befehle geben. Dazu Knöpfe, die Klicks der Welt vorenthalten.
--   local view = require("skald/overview")
--   view.start({ pos = v3(0, 0, 0), dist = 120 })
--   function tick(dt) view.tick(dt) end      -- und view.draw() in draw()
-- Mit dem Controller schiebt der linke Stick die Ansicht und der rechte den Zeiger aus skald/pointer.
local P = require("skald/pointer")
local V = {
    on = false,
    at = nil, -- Boden unter dem Zeiger
    picked = {}, -- ausgewählte Kennungen
    follow = nil,
    clicked = nil, -- Klick dieses Bildes auf die Welt: { x, y }
    keys = {
        select = "attack",
        order = "heavy",
        drag = "lock",
        fast = "sprint",
        left = "menu_prev",
        right = "menu_next",
        near = nil, -- Handlungen zum Zoomen ohne Mausrad, freiwillig
        far = nil,
    },
    range = { 16, 480 },
    pitch = { 24, 66 }, -- nah und fern
    edge = 0, -- so breit ist der Rand, an dem der Zeiger schiebt, 0 = aus
    select = true, -- Klick und Kasten wählen aus
    orders = true, -- rechte Taste schickt Ausgewählte
    area = nil, -- { x0, z0, x1, z1 }
}
-- Diese gehen nicht auf Befehl
local STAY = { "people", "buildings", "carts", "belts", "arms", "machines", "links", "wagons" }
-- Wo die Kamera hin will und wo sie ist
local want, now = { pos = v3(0, 0, 0), dist = 120, yaw = 0 }, { pos = v3(0, 0, 0), dist = 120, yaw = 0 }
local box, last, press, areas, shown = nil, nil, nil, {}, {}
local travel = nil

local function pick_list(ids)
    V.picked = ids
    if sim.on then sim:mark(ids) end
end
function V.pick(ids) pick_list(ids or {}) end

local function heading(yaw) return v3(-math.sin(math.rad(yaw)), 0, -math.cos(math.rad(yaw))) end
local function inside(p)
    local a = V.area
    if not a then return p end
    return v3(clamp(p.x, a[1], a[3]), p.y, clamp(p.z, a[2], a[4]))
end
local function place()
    -- `range = { 50, 50 }` heißt: immer gleich weit weg
    local span = math.log(V.range[2] / V.range[1])
    local k = if span > 1e-3 then clamp(math.log(now.dist / V.range[1]) / span, 0, 1) else 0
    local pitch = math.rad(V.pitch[1] + (V.pitch[2] - V.pitch[1]) * k)
    local target = v3(now.pos.x, world:ground(now.pos.x, now.pos.z) + 1.2, now.pos.z)
    local back = heading(now.yaw) * -math.cos(pitch) * now.dist
    local pos = target + back + v3(0, math.sin(pitch) * now.dist, 0)
    local floor = world:ground(pos.x, pos.z) + 2.5
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    cam.pos, cam.target = pos, target
    cam.focus = vector.magnitude(target - pos)
end
-- { pos, dist, yaw, range, area, edge }: ab jetzt führt dieser Baustein die Kamera
function V.start(o)
    o = o or {}
    for _, k in { "range", "area", "edge", "pitch", "select", "orders" } do
        if o[k] ~= nil then V[k] = o[k] end
    end
    want = { pos = o.pos or cam.target, dist = o.dist or 120, yaw = o.yaw or 0 }
    now = table.clone(want)
    V.on, V.follow, travel = true, nil, nil
    V.sent, box, last, press = nil, nil, nil, nil
    P.key, P.frame = V.keys.select, false
    P.show(true)
    place()
    cam:cut()
end
function V.stop()
    V.on = false
    P.show(false)
end
-- Dorthin fliegen
function V.go(pos, dist, yaw, secs)
    local to = { pos = inside(pos), dist = dist or want.dist, yaw = yaw or want.yaw }
    travel = { from = table.clone(now), to = to, t = 0, secs = math.max(secs or 1.2, 1e-3) }
    V.follow = nil
end
-- Wohin gezeigt wird, nil ohne Maus und Controller
function V.pointer()
    if input.pointer_x then return input.pointer_x, input.pointer_y end
    if input.pad then return P.x, P.y end
    return nil, nil
end
-- Boden unter einem Punkt des Bildes
function V.ground(x, y)
    local from, dir = ui:ray(x, y)
    local hit = world:ray(from, dir, 4000)
    if hit then return hit.pos end
    if dir.y > -0.001 then return nil end
    return from + dir * ((world:ground(want.pos.x, want.pos.z) - from.y) / dir.y)
end
local function covered(x, y)
    for _, a in shown do
        if x >= a[1] and y >= a[2] and x <= a[1] + a[3] and y <= a[2] + a[4] then return true end
    end
    return false
end
-- Diese Fläche gehört der Oberfläche: Klicks darauf meinen nicht die Welt. In draw() rufen
function V.cover(x, y, w, h) table.insert(areas, { x, y, w, h }) end
-- So breit ist ein Knopf, in den sein Text gut passt. `o` wie bei button
function V.wide(text, o)
    local size = o and o.size or 19
    local sub = if o and o.sub then ui:measure(o.sub, size * 0.84, 0) else 0
    return math.max(ui:measure(text, size, 0), sub, 34) + 26
end
-- Eine Zeile in der Mitte. Was nicht hineinpasst, wird kleiner, statt über den Rand zu stehen
local function write(x, y, w, text, size, color)
    local long = ui:measure(text, size, 0)
    if long > w - 6 then size *= math.max(w - 6, 1) / long end
    ui:text(x + w / 2, y + size * 0.34, text, { size = size, color = color, align = 0.5, spacing = 0 })
end
-- Knopf: true in dem Bild, in dem er gedrückt wurde. In draw() rufen. `o.sub`: kleine Zeile darunter, etwa ein Preis
function V.button(x, y, w, h, text, o)
    o = o or {}
    V.cover(x, y, w, h)
    local px, py = V.pointer()
    local over = px and px >= x and py >= y and px <= x + w and py <= y + h
    local fill = if o.on
        then { 0.85, 0.66, 0.34, 0.92 }
        elseif over and not o.off then { 0.20, 0.19, 0.17, 0.95 }
        else { 0.07, 0.068, 0.064, 0.86 }
    ui:rect(x, y, w, h, fill, 5)
    ui:frame(x, y, w, h, 1, { 1, 0.9, 0.7, if over then 0.45 else 0.16 }, 5)
    local color = if o.on then { 0.08, 0.06, 0.03, 1 } else { 0.95, 0.92, 0.86, if o.off then 0.35 else 1 }
    local size = o.size or 19
    if o.icon then
        ui:icon(o.icon, x + w / 2 - 12, y + h * 0.5 - 12, 24, color)
    else
        write(x, y + h * (if o.sub then 0.35 else 0.5), w, text, size, color)
        if o.sub then
            local soft = if o.on then color else { 0.98, 0.78, 0.42, color[4] }
            write(x, y + h * 0.74, w, o.sub, size * 0.84, soft)
        end
    end
    if over and o.tip then V.tip = { x = x + w / 2, y = y, text = o.tip } end
    local hit = press and not o.off and press[1] >= x and press[2] >= y and press[1] <= x + w and press[2] <= y + h
    if hit then press = nil end
    return hit or false
end

local function steer(dt)
    local fast = if input:down(V.keys.fast) then 2.6 else 1
    local mx, my = input.x, input.y
    local px, py = V.pointer()
    if px and V.edge > 0 then
        if px < V.edge then mx -= 1 elseif px > ui.width - V.edge then mx += 1 end
        if py < V.edge then my += 1 elseif py > 1080 - V.edge then my -= 1 end
    end
    if mx ~= 0 or my ~= 0 then
        V.follow, travel = nil, nil
        local f = heading(want.yaw)
        local step = (f * my + v3(-f.z, 0, f.x) * mx) * want.dist * 0.75 * fast * dt
        want.pos = inside(want.pos + step)
    end
    if input:down(V.keys.left) then want.yaw += 80 * dt end
    if input:down(V.keys.right) then want.yaw -= 80 * dt end
    if px and input:down(V.keys.drag) and last then want.yaw -= (px - last[1]) * 0.25 end
    last = if px then { px, py } else nil
    local wheel = if px and covered(px, py) then 0 else input.wheel
    if V.keys.near and input:down(V.keys.near) then wheel += 8 * dt end
    if V.keys.far and input:down(V.keys.far) then wheel -= 8 * dt end
    if wheel ~= 0 then
        travel = nil
        local before = want.dist
        want.dist = clamp(before * 0.84 ^ wheel, V.range[1], V.range[2])
        -- Was unter dem Zeiger liegt, bleibt dort
        if V.at and not V.follow then
            local k = want.dist / before
            local p = v3(V.at.x, 0, V.at.z)
            want.pos = inside(p + (want.pos - p) * k)
        end
    end
end
local function choose()
    local px, py = V.pointer()
    if not px then return end
    if input:pressed(V.keys.select) then
        if covered(px, py) then
            press = { px, py }
        else
            V.clicked = { px, py }
            box = if V.select then { px, py } else nil
        end
    end
    if box and not input:down(V.keys.select) then
        local wide = math.abs(px - box[1]) > 8 or math.abs(py - box[2]) > 8
        if wide then
            pick_list(sim:inside(box[1], box[2], px, py))
        else
            local from, dir = ui:ray(px, py)
            local id = sim:pick(from, dir)
            pick_list(if id then { id } else {})
        end
        box = nil
    end
    if V.orders and input:pressed(V.keys.order) and #V.picked > 0 and V.at and not covered(px, py) then
        local movers = {}
        for _, id in V.picked do
            local kind = sim:kind(id)
            if kind and not table.find(STAY, kind) then table.insert(movers, id) end
        end
        if #movers > 0 then
            sim:send(movers, V.at)
            V.sent = { pos = V.at, t = time.now }
        end
    end
end
function V.tick(dt)
    if not V.on then return end
    V.clicked, press, shown, areas = nil, nil, areas, {}
    V.tip = nil
    local px, py = V.pointer()
    V.at = if px then V.ground(px, py) else V.ground(ui.width / 2, 540)
    V.over = px and covered(px, py) or false
    steer(dt)
    if sim.on then choose() end
    if V.follow then
        local p = sim:pos(V.follow)
        if p then want.pos = p else V.follow = nil end
    end
    if travel then
        travel.t += dt / travel.secs
        local k = smooth(math.min(travel.t, 1))
        local a, b = travel.from, travel.to
        -- Weite Wege steigen dabei auf
        local far = vector.magnitude(b.pos - a.pos)
        local rise = 1 + math.min(far / (a.dist + b.dist), 2) * 4 * k * (1 - k)
        now.pos = a.pos + (b.pos - a.pos) * k
        now.dist = math.exp(lerp(math.log(a.dist), math.log(b.dist), k)) * rise
        now.yaw = a.yaw + wrap(b.yaw - a.yaw) * k
        want = { pos = now.pos, dist = now.dist, yaw = now.yaw }
        if travel.t >= 1 then travel = nil end
    else
        local r = if V.follow then 6 else 11
        now.pos = v3(damp(now.pos.x, want.pos.x, r, dt), 0, damp(now.pos.z, want.pos.z, r, dt))
        now.dist = damp(now.dist, want.dist, 10, dt)
        now.yaw = damp(now.yaw, want.yaw, 12, dt)
    end
    place()
end
-- Kasten, Ziel des letzten Befehls und Hinweis am Knopf
function V.draw()
    if not V.on then return end
    local px, py = V.pointer()
    if box and px and (math.abs(px - box[1]) > 8 or math.abs(py - box[2]) > 8) then
        local x, y = math.min(px, box[1]), math.min(py, box[2])
        local w, h = math.abs(px - box[1]), math.abs(py - box[2])
        ui:rect(x, y, w, h, { 1, 0.85, 0.5, 0.08 })
        ui:frame(x, y, w, h, 1.5, { 1, 0.85, 0.5, 0.8 })
    end
    if V.sent and time.now - V.sent.t < 0.7 then
        local k = (time.now - V.sent.t) / 0.7
        local x, y, seen = ui:project(V.sent.pos)
        if seen then ui:ring(x, y, 6 + 22 * k, 2.5, 1, { 1, 0.85, 0.5, 1 - k }) end
    end
    if V.tip then
        local lines = string.split(V.tip.text, "\n")
        local w = 0
        for _, l in lines do w = math.max(w, ui:measure(l, 18, 0)) end
        local h = #lines * 24 + 16
        local x = clamp(V.tip.x - w / 2 - 14, 8, ui.width - w - 36)
        local y = if V.tip.y - h - 8 > 0 then V.tip.y - h - 8 else V.tip.y + 60
        ui:rect(x, y, w + 28, h, { 0.05, 0.048, 0.045, 0.94 }, 5)
        for i, l in lines do
            ui:text(x + 14, y + 6 + i * 24 - 4, l, { size = 18, color = { 0.95, 0.92, 0.86, 1 }, spacing = 0 })
        end
    end
end
return V

-- The map: every room that was seen, drawn from the tiles themselves. A changed map needs no other picture.
local rooms = require("rooms")
local wanderer = require("wanderer")
local C = { open = 0 }
local ground = canvas:map("ground")
local statues, hearts = world:all("statue"), world:all("heart")
local K = 15 -- points of the screen per tile

-- Rows of free tiles in a room as { x, y, length }, found once
local function hollow(r)
    if r.hollow then return r.hollow end
    r.hollow = {}
    for y = r.low.y, r.high.y - 1 do
        local from = nil
        for x = r.low.x, r.high.x do
            local tile = if x < r.high.x then ground:get(v2(x + 0.5, y + 0.5)) else "rock"
            local free = tile ~= "rock" and tile ~= "up" and tile ~= "down"
            if free and not from then
                from = x
            elseif from and not free then
                table.insert(r.hollow, { from, y, x - from })
                from = nil
            end
        end
    end
    return r.hollow
end
rooms.on_enter(function(r)
    if store.run then store.run.seen[tostring(r.id)] = true end
end)
function C.seen()
    local n = 0
    for _ in store.run.seen do
        n += 1
    end
    return n
end

function C.tick(dt) C.open = clamp(C.open + (if input:down("chart") then dt else -dt) * 7, 0, 1) end
function C.draw()
    if C.open == 0 then return end
    local a = smooth(C.open)
    local size = ground.high - ground.low
    local left, low = (ui.width - size.x * K) / 2, 540 + size.y * K / 2
    local function at(p) return left + (p.x - ground.low.x) * K, low - (p.y - ground.low.y) * K end
    ui:rect(0, 0, ui.width, 1080, { 0.01, 0.015, 0.03, 0.82 * a })
    local here = rooms.now
    for _, r in rooms.all do
        if not store.run.seen[tostring(r.id)] then continue end
        local color = if r == here then { 0.42, 0.66, 0.80, a } else { 0.22, 0.32, 0.46, a }
        for _, h in hollow(r) do
            local x, y = at(v2(h[1], h[2] + 1))
            ui:rect(x, y, h[3] * K, K, color)
        end
    end
    for _, e in statues do
        if store.run.seen[tostring(rooms.at(e.pos).id)] then
            local x, y = at(e.pos)
            ui:rect(x - 5, y - 22, 10, 22, { 0.5, 1, 1, a }, 3)
        end
    end
    for _, e in hearts do
        if e.visible and store.run.seen[tostring(rooms.at(e.pos).id)] then
            local x, y = at(e.pos)
            ui:icon("heart", x - 11, y - 11, 22, { 1, 0.4, 0.42, a })
        end
    end
    local x, y = at(wanderer.who.pos)
    ui:ring(x, y - 10, 9 + math.sin(time.now * 5) * 2, 3, 1, { 1, 0.85, 0.5, a })
    ui:text(ui.width / 2, 130, here.name, { size = 40, align = 0.5, spacing = 4, color = { 0.92, 0.97, 1, a } })
end

return C

-- Rooms: the camera stays in the one the hero is in. Which there are and how they look is in rooms.toml.
local show = require("show")
local R = { all = data("rooms").room, now = nil }
local EDGE = 0.4 -- metres beyond the door before the picture changes, so that it does not flicker on the threshold
local listeners = {}
local ambient = { 0.30, 0.34, 0.52 } -- of a room that does not say anything else

for i, r in R.all do
    r.id = i
    r.low, r.high = v2(r.area[1], r.area[2]), v2(r.area[3], r.area[4])
end

-- f(room) at every change
function R.on_enter(f) table.insert(listeners, f) end

local function holds(r, at, more)
    return at.x > r.low.x - more and at.x < r.high.x + more and at.y > r.low.y - more and at.y < r.high.y + more
end
function R.at(at)
    for _, r in R.all do
        if holds(r, at, 0) then return r end
    end
    return nil
end
function R.has(at) return R.now ~= nil and holds(R.now, at, 0) end

function R.enter(r)
    R.now = r
    canvas:set({ bounds = r.area, ambient = r.ambient or ambient })
    canvas:jump()
    show.blink()
    for _, f in listeners do
        f(r)
    end
end
function R.step(at)
    if R.now and holds(R.now, at, EDGE) then return end
    local r = R.at(at)
    if r then R.enter(r) end
end

return R

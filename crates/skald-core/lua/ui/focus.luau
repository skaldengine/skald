local M = require("skald/motion")
local F = { ok = { "menu_ok", "use" }, back = { "menu_back", "pause" }, sound = nil }

local stack, chosen = {}, {}
local spots, new, layer = {}, {}, nil
local held, repeats = nil, 0
local scrolls = {}
local where = {}

function F.top() return stack[#stack] end
function F.enter(name, l)
    F.leave(name)
    table.insert(stack, { name = name, l = l, fresh = true })
end
function F.leave(name)
    for i, s in stack do
        if s.name == name then
            table.remove(stack, i)
            return
        end
    end
end
function F.forget(name) chosen[name] = nil end
function F.begin() new = {} end
function F.finish()
    spots = new
    layer = nil
    local t = F.top()
    if not t then return end
    local at, old = chosen[t.name], where[t.name]
    local first, given, close, far
    for _, s in spots do
        if s.layer == t.name and not s.node.disabled then
            if s.key == at then
                where[t.name] = s
                return
            end
            if s.node.first then given = given or s end
            first = first or s
            local d = old and old.key == at and old.node.stay and math.abs(s.x - old.x) + math.abs(s.y - old.y) * 1.5
            if d and (not far or d < far) then
                close, far = s, d
            end
        end
    end
    local s = given or close or first
    chosen[t.name] = if s then s.key else nil
end
function F.layer(name) layer = name end
local ox, oy, zoom = 0, 0, 1
function F.origin(x, y, k)
    ox, oy, zoom = x, y, k
end
function F.add(key, node, x, y, w, h)
    local s = { key = key, node = node, x = x, y = y, w = w, h = h, layer = layer }
    s.left, s.top, s.wide, s.high = ox + x * zoom, oy + y * zoom, w * zoom, h * zoom
    table.insert(new, s)
end
function F.is(key)
    local t = F.top()
    return t ~= nil and chosen[t.name] == key
end
function F.set(id)
    local t = F.top()
    if t then chosen[t.name] = t.name .. "/" .. id end
end
function F.now()
    local t = F.top()
    if not t then return nil end
    for _, s in spots do
        if s.key == chosen[t.name] then return s end
    end
    return nil
end

function F.place(id)
    local t = F.top()
    for _, s in spots do
        if t and s.key == t.name .. "/" .. id and not s.node.disabled then
            return s.left + s.wide / 2, s.top + s.high / 2
        end
    end
    return nil
end

local SPILL = 4
function F.scroll(key, n, x, y, w, h)
    local over = math.max((n._inner or 0) - h, 0)
    local s = scrolls[key] or { to = 0 }
    scrolls[key] = s
    for _, p in spots do
        if F.is(p.key) and p.x >= x - 1 and p.x <= x + w and s.at then
            local top = p.y - y + s.at
            if top - 24 < s.to then s.to = top - 24 end
            if top + p.h + 24 > s.to + h then s.to = top + p.h + 24 - h end
        end
    end
    if n.follow == "end" then s.to = over end
    s.to = clamp(s.to + (n.by or 0), 0, over)
    s.at = M.spring(key .. "#scroll", s.to, 16)
    n._scroll = s.at
    if over > 0 and not n.quiet then
        local high = math.max(h * h / (h + over), 30)
        ui:rect(x + w - 3, y + (h - high) * s.at / over, 3, high, { 1, 1, 1, 0.28 }, 1.5)
    end
    ui:clip(x - SPILL, y - SPILL, w + SPILL * 2, h + SPILL * 2)
    return 1
end

local WAY = { left = { -1, 0 }, right = { 1, 0 }, up = { 0, -1 }, down = { 0, 1 } }
local function nearest(from, way)
    local best, cost
    local dx, dy = way[1], way[2]
    for _, s in spots do
        if s.layer ~= from.layer or s.key == from.key or s.node.disabled then continue end
        local ahead = if dx ~= 0
            then (s.x + s.w / 2 - from.x - from.w / 2) * dx
            else (s.y + s.h / 2 - from.y - from.h / 2) * dy
        local aside = if dx ~= 0
            then math.max(s.y - from.y - from.h, from.y - s.y - s.h, 0)
            else math.max(s.x - from.x - from.w, from.x - s.x - s.w, 0)
        local off = if dx ~= 0
            then math.abs(s.y + s.h / 2 - from.y - from.h / 2)
            else math.abs(s.x + s.w / 2 - from.x - from.w / 2)
        if ahead < 2 then continue end
        local c = ahead + aside * 3 + off * 0.3
        if not cost or c < cost then
            best, cost = s, c
        end
    end
    return best
end
local function around(from, way)
    local best, far
    for _, s in spots do
        if s.layer ~= from.layer or s.node.disabled then continue end
        if math.abs(way[1]) > 0 and math.abs(s.y - from.y) > from.h then continue end
        if math.abs(way[2]) > 0 and math.abs(s.x - from.x) > from.w then continue end
        local v = -(s.x * way[1] + s.y * way[2])
        if not far or v > far then
            best, far = s, v
        end
    end
    return best
end

function F.move(name)
    local from = F.now()
    if not from then return end
    local n = from.node
    if n.turned and (name == "left" or name == "right") then
        n.turned(if name == "left" then -1 else 1)
        return
    end
    local s = nearest(from, WAY[name]) or around(from, WAY[name])
    if s and s.key ~= from.key then
        chosen[from.layer] = s.key
        if F.sound then audio:play(F.sound) end
        if s.node.focused then s.node.focused() end
    end
end

function F.stick()
    if not input.steers then return input.x, input.y end
    local function on(n) return if input:down("menu_" .. n) then 1 else 0 end
    return on("right") - on("left"), on("up") - on("down")
end
local function direction()
    for _, n in { "up", "down", "left", "right" } do
        if input:down("menu_" .. n) or input:down(n) then return n end
    end
    local x, y = F.stick()
    if math.max(math.abs(x), math.abs(y)) < 0.55 then return nil end
    if math.abs(x) > math.abs(y) then return if x < 0 then "left" else "right" end
    return if y > 0 then "up" else "down"
end
local function any(list, without)
    for _, a in list do
        if a ~= without and input:pressed(a) then return true end
    end
    return false
end

local JOLT = 6
function F.mouse()
    local x, y, awake = nil, nil, false
    return function(to_x, to_y, keys)
        if keys or not to_x or not x then
            x, y, awake = to_x, to_y, false
            return false
        end
        if math.abs(to_x - x) + math.abs(to_y - y) <= (if awake then 0.5 else JOLT) then return false end
        x, y, awake = to_x, to_y, true
        return true
    end
end

local mouse, shown = F.mouse(), false
local function pointed(t, keys)
    local x, y = input.pointer_x, input.pointer_y
    local moved = mouse(x, y, keys) or input:pressed("menu_click")
    if not x then return false end
    for i = #spots, 1, -1 do
        local s = spots[i]
        if s.layer == t.name and not s.node.disabled and x >= s.left and x <= s.left + s.wide then
            if y >= s.top and y <= s.top + s.high then
                if moved and chosen[t.name] ~= s.key then
                    chosen[t.name] = s.key
                    if s.node.focused then s.node.focused() end
                end
                return chosen[t.name] == s.key
            end
        end
    end
    return false
end

function F.update(real, U)
    local t = F.top()
    if (t ~= nil) ~= shown then
        shown = t ~= nil
        input:cursor(shown)
    end
    if not t then
        held = nil
        mouse(nil)
        return
    end
    local d = direction()
    local over = pointed(t, d ~= nil)
    if d ~= held then
        held, repeats = d, 0.38
        if d then F.move(d) end
    elseif d then
        repeats -= real
        if repeats <= 0 then
            repeats = 0.11
            F.move(d)
        end
    end
    local page, by, s = t.l.o.page, 0, F.now()
    if page then by = (if input:pressed("menu_next") then 1 else 0) - (if input:pressed("menu_prev") then 1 else 0) end
    local n = if s and not s.node.disabled then s.node else {}
    local more, other = n.more and input:pressed("menu_more"), n.other and input:pressed("menu_reset")
    local ok = any(F.ok, if by ~= 0 or more or other then "use" else nil) or over and input:pressed("menu_click")
    local back = any(F.back)
    if t.fresh then
        t.fresh, ok, back, more, other, by = false, false, false, false, false, 0
    end
    input:seize()
    if ok or more or other then
        local f = n[if ok then "on" elseif more then "more" else "other"]
        if f then f() end
    elseif by ~= 0 then
        page(by)
    elseif back then
        local o = t.l.o
        if o.back then o.back() elseif o.back == nil then U.hide(t.name) end
    end
end

return F

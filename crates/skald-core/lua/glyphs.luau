local G = {}

local XBOX = {
    South = { "A", { 0.42, 0.80, 0.36 } },
    East = { "B", { 0.93, 0.33, 0.29 } },
    West = { "X", { 0.30, 0.60, 0.95 } },
    North = { "Y", { 0.96, 0.78, 0.25 } },
}
local SONY = {
    South = { 0.55, 0.70, 0.98 },
    East = { 0.98, 0.50, 0.48 },
    West = { 0.93, 0.62, 0.88 },
    North = { 0.42, 0.85, 0.72 },
}
local SHOULDER = {
    LeftTrigger = { "LB", "L1" },
    RightTrigger = { "RB", "R1" },
    LeftTrigger2 = { "LT", "L2" },
    RightTrigger2 = { "RT", "R2" },
}
local STICK = {
    LeftThumb = "L",
    RightThumb = "R",
    LeftStickUp = { "L", 0, -1 },
    LeftStickDown = { "L", 0, 1 },
    LeftStickLeft = { "L", -1, 0 },
    LeftStickRight = { "L", 1, 0 },
    RightStickUp = { "R", 0, -1 },
    RightStickDown = { "R", 0, 1 },
    RightStickLeft = { "R", -1, 0 },
    RightStickRight = { "R", 1, 0 },
}
local CROSS = { DPadUp = { 0, -1 }, DPadDown = { 0, 1 }, DPadLeft = { -1, 0 }, DPadRight = { 1, 0 } }
local MOUSE = { Mouse = 0, MouseLeft = 1, MouseRight = 2, MouseMiddle = 3, WheelUp = 4, WheelDown = 5 }
local ARROW = { ArrowUp = { 0, -1 }, ArrowDown = { 0, 1 }, ArrowLeft = { -1, 0 }, ArrowRight = { 1, 0 } }

local function rgba(c, a) return { c[1], c[2], c[3], a } end
local DARK = { 0.05, 0.055, 0.065 }
local LIGHT = { 0.92, 0.93, 0.95 }

local function label(x, y, t, size, c, a)
    local fat = clamp((21 - size) * 0.016, 0, 0.13)
    ui:text(x, y + size * 0.5, t, { size = size, align = 0.5, color = rgba(c, a), shadow = 0, weight = fat })
end

function G.arrow(x, y, dx, dy, r, c, thick)
    local tx, ty = x + dx * r * 0.5, y + dy * r * 0.5
    local bx, by = x - dx * r * 0.5, y - dy * r * 0.5
    ui:line(tx, ty, bx - dy * r, by + dx * r, thick or r * 0.36, c)
    ui:line(tx, ty, bx + dy * r, by - dx * r, thick or r * 0.36, c)
end

local function face(name, x, y, h, a)
    local r = h * 0.5
    ui:rect(x, y - r, h, h, rgba(DARK, 0.92 * a), r)
    if not settings.playstation then
        local g = XBOX[name]
        ui:ring(x + r, y, r, h * 0.055, 1, rgba(g[2], a))
        label(x + r, y, g[1], h * 0.46, g[2], a)
        return h
    end
    local c, k, w = rgba(SONY[name], a), h * 0.2, h * 0.075
    ui:ring(x + r, y, r, h * 0.045, 1, rgba(LIGHT, 0.45 * a))
    local cx = x + r
    if name == "South" then
        ui:line(cx - k, y - k, cx + k, y + k, w, c)
        ui:line(cx - k, y + k, cx + k, y - k, w, c)
    elseif name == "East" then
        ui:ring(cx, y, k * 1.25, w, 1, c)
    elseif name == "West" then
        ui:frame(cx - k, y - k, k * 2, k * 2, w, c, w * 0.3)
    else
        local top, base = y - k * 1.2, y + k * 0.85
        ui:line(cx, top, cx + k * 1.2, base, w, c)
        ui:line(cx + k * 1.2, base, cx - k * 1.2, base, w, c)
        ui:line(cx - k * 1.2, base, cx, top, w, c)
    end
    return h
end

local function plate(x, y, w, h, a, r)
    ui:rect(x, y - h * 0.5, w, h, rgba(DARK, 0.92 * a), r)
    ui:frame(x, y - h * 0.5, w, h, math.max(1.2, h * 0.045), rgba(LIGHT, 0.55 * a), r)
end

local function dpad(x, y, h, a, d)
    local t, l = h * 0.32, h * 0.94
    local cx = x + h * 0.5
    local c = rgba(LIGHT, 0.30 * a)
    ui:rect(cx - t * 0.5, y - l * 0.5, t, l, c, h * 0.06)
    ui:rect(cx - l * 0.5, y - t * 0.5, l, t, c, h * 0.06)
    local on = rgba(LIGHT, a)
    local px, py = cx + d[1] * l * 0.33, y + d[2] * l * 0.33
    ui:rect(px - t * 0.5, py - t * 0.5, t, t, on, h * 0.06)
    return h
end

local function stick(x, y, h, a, d)
    local r = h * 0.5
    ui:ring(x + r, y, r, h * 0.05, 1, rgba(LIGHT, 0.4 * a))
    local side = if type(d) == "table" then d[1] else d
    local k = r * 0.66
    local dx, dy = 0, 0
    if type(d) == "table" then
        dx, dy = d[2], d[3]
    end
    ui:rect(x + r - k + dx * r * 0.22, y - k + dy * r * 0.22, k * 2, k * 2, rgba(DARK, 0.95 * a), k)
    ui:ring(x + r + dx * r * 0.22, y + dy * r * 0.22, k, h * 0.055, 1, rgba(LIGHT, a))
    label(x + r + dx * r * 0.22, y + dy * r * 0.22, side, h * 0.3, LIGHT, a)
    if dx ~= 0 or dy ~= 0 then G.arrow(x + r + dx * r * 1.25, y + dy * r * 1.25, dx, dy, h * 0.1, rgba(LIGHT, a)) end
    return h
end

local function mouse(x, y, h, a, part)
    local w = h * 0.68
    local top, c = y - h * 0.5, rgba(LIGHT, a)
    ui:rect(x, top, w, h, rgba(DARK, 0.92 * a), w * 0.5)
    if part == 1 or part == 2 then
        local left = if part == 1 then x + w * 0.1 else x + w * 0.54
        ui:rect(left, top + h * 0.09, w * 0.36, h * 0.33, c, w * 0.15)
    end
    ui:frame(x, top, w, h, h * 0.055, rgba(LIGHT, 0.7 * a), w * 0.5)
    ui:line(x + w * 0.08, y - h * 0.04, x + w * 0.92, y - h * 0.04, h * 0.045, rgba(LIGHT, 0.5 * a))
    if part >= 3 then
        ui:rect(x + w * 0.4, top + h * 0.14, w * 0.2, h * 0.24, c, w * 0.1)
        if part == 4 then G.arrow(x + w * 0.5, top - h * 0.12, 0, -1, h * 0.11, c) end
        if part == 5 then G.arrow(x + w * 0.5, y + h * 0.2, 0, 1, h * 0.11, c) end
    end
    return w
end

local STEERS = { Throttle = true, Brake = true, Clutch = true, Handbrake = true, SteerLeft = true, SteerRight = true }
local function printed(name)
    local wheel = STEERS[name] or name:find(":", 1, true) or name:match("^Button%d") or name:match("^Hat%u")
    return settings:key_name(name, if wheel or name:match("^Axis%d") then "wheel" else "keys")
end

local function cap(name, x, y, h, a)
    local d = ARROW[name]
    local text = printed(name)
    local size = h * (if #text > 2 then 0.39 else 0.46)
    local w = if d then h else math.max(h, ui:measure(text, size) + h * 0.55)
    local r = h * 0.2
    ui:rect(x, y - h * 0.5 + h * 0.06, w, h, { 0, 0, 0, 0.6 * a }, r)
    plate(x, y, w, h, a, r)
    ui:rect(x + h * 0.1, y - h * 0.42, w - h * 0.2, h * 0.72, { 1, 1, 1, 0.07 * a }, r * 0.7)
    if d then
        G.arrow(x + w * 0.5, y, d[1], d[2], h * 0.17, rgba(LIGHT, a))
    else
        label(x + w * 0.5, y - h * 0.03, text, size, LIGHT, a)
    end
    return w
end

local function thumb(text, x, y, h, a)
    if text == "" then return stick(x, y, h, a, "") end
    local w = math.max(h, ui:measure(text, h * 0.42) + h * 0.8)
    plate(x, y, w, h * 0.9, a, h * 0.45)
    label(x + w * 0.5, y, text, h * 0.42, LIGHT, a)
    return w
end

function G.draw(name, x, y, h, a)
    a = a or 1
    if name:sub(1, 1) == "@" then return thumb(name:sub(2), x, y, h, a) end
    if XBOX[name] then return face(name, x, y, h, a) end
    if CROSS[name] then return dpad(x, y, h, a, CROSS[name]) end
    if STICK[name] then return stick(x, y, h, a, STICK[name]) end
    if MOUSE[name] then return mouse(x, y, h, a, MOUSE[name]) end
    local s = SHOULDER[name]
    if s or name == "Start" or name == "Select" or name == "Mode" then
        local text = if s then s[if settings.playstation then 2 else 1] else settings:key_name(name, "pad")
        local w = math.max(h * 1.35, ui:measure(text, h * 0.36) + h * 0.7)
        plate(x, y, w, h * 0.84, a, h * 0.3)
        label(x + w * 0.5, y, text, h * 0.36, LIGHT, a)
        return w
    end
    return cap(name, x, y, h, a)
end

function G.width(name, h)
    if name == "@" then return h end
    if name:sub(1, 1) == "@" then return math.max(h, ui:measure(name:sub(2), h * 0.42) + h * 0.8) end
    if MOUSE[name] then return h * 0.68 end
    if XBOX[name] or CROSS[name] or STICK[name] or ARROW[name] then return h end
    local s = SHOULDER[name]
    if s then return math.max(h * 1.35, ui:measure(s[1], h * 0.36) + h * 0.7) end
    if name == "Start" or name == "Select" or name == "Mode" then
        return math.max(h * 1.35, ui:measure(settings:key_name(name, "pad"), h * 0.36) + h * 0.7)
    end
    local text = printed(name)
    return math.max(h, ui:measure(text, h * (if #text > 2 then 0.39 else 0.46)) + h * 0.55)
end

local cached, second, stamp = {}, {}, nil
function G.of(action, device)
    if not stamp then
        cached, second = {}, {}
        for _, a in settings:actions() do
            cached[a.name] = a
            for _, k in a.keys2 do
                second[k] = true
            end
        end
        stamp = true
    end
    local a = cached[action]
    if not a then return nil end
    if type(device) == "string" then return a[device][1] end
    if not device and input.touch then return a.touch and "@" .. a.touch end
    local from = device or input
    if from.steers and a.wheel[1] then return a.wheel[1] end
    if from.pad then return a.pad[1] end
    if from.id == "keys2" then return a.keys2[1] end
    for _, k in a.keys do
        if not from.id or not second[k] then return k end
    end
    return nil
end
function G.forget() stamp = nil end
on("setting", G.forget)

function G.action(action, x, y, h, a, device)
    local n = G.of(action, device)
    return if n then G.draw(n, x, y, h, a) else 0
end

function G.hint(action, text, x, y, h, a, color, device)
    h = h or 34
    local w = G.action(action, x, y, h, a, device)
    if w > 0 then
        w += h * 0.32
    end
    local c = color or LIGHT
    return w + ui:text(x + w, y + h * 0.27, text, { size = h * 0.54, color = rgba(c, a or 1) })
end

return G

-- Welche Taste was tut, als Zeile am Rand, und die eine Taste, auf die es gerade ankommt. Gezeichnet wird, womit
-- gerade gespielt wird: Tasten und Maus oder der Controller, so wie sie belegt sind. Aufruf über skald/board:
--   board.keys({ { "move", "Walk" }, { "look", "Look around" }, { "attack", "Strike" } }, { secs = 14 })
--   board.press("use", "Play again")
local B = require("skald/board")
local G = require("skald/glyphs")
local K = {}

-- Was keine Handlung ist, sondern ein Stick, die Maus oder mehrere Tasten
local AXES = {
    move = { keys = { "up", "left", "down", "right" }, pad = "LeftThumb" },
    sides = { keys = { "left", "right" }, pad = "LeftThumb" },
    look = { keys = {}, mouse = "Mouse", pad = "RightThumb" },
    wheel = { keys = {}, mouse = "MouseMiddle" }, -- auf dem Controller gibt es keins
}

local function on_pad(device)
    if type(device) == "string" then return device == "pad" end
    return (device or input).pad
end
-- Namen der Tasten für eine Handlung oder eine Liste davon
function K.names(what, device)
    local out = {}
    for _, w in if type(what) == "table" then what else { what } do
        local key, axis = G.of(w, device), AXES[w]
        if key then
            table.insert(out, key)
        elseif axis and on_pad(device) then
            if axis.pad then table.insert(out, axis.pad) end
        elseif axis then
            for _, a in axis.keys do
                local k = G.of(a, device)
                if k then table.insert(out, k) end
            end
            if axis.mouse then table.insert(out, axis.mouse) end
        end
    end
    return out
end

local function item(what, text, h, device)
    local keys, w = K.names(what, device), 0
    for i, n in keys do
        w += G.width(n, h) + (if i > 1 then h * 0.12 else 0)
    end
    if #keys > 0 then w += h * 0.32 end
    return { keys = keys, text = text, w = w + ui:measure(text, h * 0.56) }
end
local function show(it, x, y, h, a)
    for i, n in it.keys do
        if i > 1 then x += h * 0.12 end
        x += G.draw(n, x, y, h, a)
    end
    if #it.keys > 0 then x += h * 0.32 end
    local c = B.style.color
    ui:text(x, y + h * 0.2, it.text, { size = h * 0.56, color = { c[1], c[2], c[3], a } })
end
local function back(x, y, w, h, a)
    local c = B.style.back
    ui:rect(x, y, w, h, { c[1], c[2], c[3], c[4] * a }, B.style.radius)
end

-- list: { Handlung oder Liste davon, Text }. o: secs, a, size, at, x, y, view, device. true, solange etwas dasteht
function K.row(list, o)
    o = o or {}
    local a = o.a or 1
    if o.secs then a *= smooth(clamp((o.secs - time.now) / 0.8, 0, 1)) end
    if a <= 0 then return false end
    local h, gap, wide = o.size or 30, 30, ui.width
    if o.view then
        local _, _, w = ui:view(o.view)
        wide = w
    end
    -- Was nicht mehr in die Zeile passt, beginnt die nächste
    local lines, line, most = {}, nil, 0
    for _, r in list do
        local it = item(r[1], r[2], h, o.device)
        if #it.keys == 0 then continue end
        if not line or line.w + gap + it.w > wide - 2 * B.style.margin - 28 then
            line = { items = {}, w = -gap }
            table.insert(lines, line)
        end
        table.insert(line.items, it)
        line.w += gap + it.w
        most = math.max(most, line.w)
    end
    if #lines == 0 then return false end
    local row = h + 14
    local x, y = B.place(o, most + 28, row * #lines, "bottom left")
    back(x, y, most + 28, row * #lines, a)
    for i, l in lines do
        local px = x + 14
        for _, it in l.items do
            show(it, px, y + (i - 0.5) * row, h, a)
            px += it.w + gap
        end
    end
    return true
end

-- Eine Taste und was sie jetzt tut, unten in der Mitte. o: a, size, at, x, y, view, device
function K.press(what, text, o)
    o = o or {}
    local h, a = o.size or 36, o.a or 1
    local it = item(what, text, h, o.device)
    local x, y = B.place(o, it.w + 40, h + 16, "bottom")
    back(x, y, it.w + 40, h + 16, a)
    show(it, x + 20, y + h / 2 + 8, h, a)
end

return K

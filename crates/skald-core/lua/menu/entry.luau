-- Etwas Kurzes eintippen: eine Adresse, eine Zahl, einen Code. Auf der Tastatur, oder mit Maus und Controller auf
-- den Feldern, die dazu auf dem Bildschirm stehen.
local B = require("skald/menu/base")
local D = require("skald/menu/dialog")
local E = {}

-- Diese Tasten heißen nicht wie ihr Zeichen, oder das Zeichen hängt an der Umschalttaste
local SIGNS = { Period = ".", Comma = ".", NumpadDecimal = ".", NumpadComma = ".", Semicolon = ":", Minus = "-" }
for i = 0, 9 do
    SIGNS[`Digit{i}`], SIGNS[`Numpad{i}`] = tostring(i), tostring(i)
end
local WAYS = { ArrowLeft = { -1, 0 }, ArrowRight = { 1, 0 }, ArrowUp = { 0, -1 }, ArrowDown = { 0, 1 } }

-- Welches Zeichen eine Taste schreibt, nil wenn keines. `raised`: kurz davor wurde die Umschalttaste gedrückt
function E.sign(key, raised, allowed)
    local c = if raised and key == "Period" then ":" else SIGNS[key]
    if not c then
        c = settings:key_name(key, "keys")
        if not c or #c ~= 1 then return nil end
    end
    for _, x in { c, string.lower(c), string.upper(c) } do
        if string.find(allowed, x, 1, true) then return x end
    end
    return nil
end

-- o: { title, text, value, keys = "1234567890.:", most = 40, done = f(text), back = f }
function E.open(o)
    local allowed = o.keys or "1234567890.:"
    local most = o.most or 40
    local wide = if #allowed > 14 then 10 else 6
    local p = { raw = true, value = o.value or "", at = 1, raised = false }
    -- Felder: die Zeichen, dahinter löschen und fertig
    local fields = {}
    for i = 1, #allowed do
        table.insert(fields, string.sub(allowed, i, i))
    end
    local rows = math.ceil(#allowed / wide)
    local signs = #fields
    table.insert(fields, "erase")
    table.insert(fields, "done")

    local function add(c)
        if #p.value >= most then return end
        p.value ..= c
        B.sound("move")
    end
    local function erase()
        p.value = string.sub(p.value, 1, -2)
        B.sound("move")
    end
    local function done()
        if p.value == "" then return end
        B.sound("ok")
        B.pop(p)
        o.done(p.value)
    end
    local function leave()
        B.sound("back")
        B.pop(p)
        if o.back then o.back() end
    end
    local function push(i)
        if fields[i] == "erase" then
            erase()
        elseif fields[i] == "done" then
            done()
        else
            add(fields[i])
        end
    end
    -- Von Feld zu Feld. Unter den Zeichen liegen die zwei breiten
    local function step(x, y)
        local i = p.at
        if i > signs then
            if x ~= 0 then i = if i == signs + 1 then signs + 2 else signs + 1 end
            if y < 0 then i = math.min(signs, (rows - 1) * wide + (if i > signs + 1 then wide else 1)) end
        elseif y > 0 and i + wide > signs then
            i = if (i - 1) % wide < wide / 2 then signs + 1 else signs + 2
        else
            i = clamp(i + x, 1, signs)
            if i + y * wide >= 1 then i += y * wide end
        end
        if i ~= p.at then B.sound("move") end
        p.at = i
    end
    local boxes = {}
    local function under()
        local x, y = input.pointer_x, input.pointer_y
        if not x then return nil end
        for i, b in boxes do
            if x >= b[1] and x < b[1] + b[3] and y >= b[2] and y < b[2] + b[4] then return i end
        end
        return nil
    end
    local function click()
        local i = under()
        if i then push(i) end
    end
    local function key(name)
        if name == "" then return leave() end
        if name == "Backspace" or name == "Delete" then return erase() end
        if name == "Enter" or name == "NumpadEnter" then return done() end
        if name == "MouseLeft" then return click() end
        if WAYS[name] then return step(WAYS[name][1], WAYS[name][2]) end
        local shift = name == "ShiftLeft" or name == "ShiftRight"
        local c = if shift then nil else E.sign(name, p.raised, allowed)
        p.raised = shift
        if c then add(c) end
    end

    settings:listen("keys")
    function p.update(n)
        local name = settings:heard()
        if name then
            key(name)
            -- Eine Taste, dann hört das Fenster auf zu lauschen
            if B.top() == p then settings:listen("keys") end
            return
        end
        local x, y = input.pointer_x, input.pointer_y
        if x and (x ~= p.x or y ~= p.y) then
            p.x, p.y = x, y
            p.at = under() or p.at
        end
        -- Der Controller, und was zwischen zwei Tasten hindurchrutscht
        if n.x ~= 0 or n.y ~= 0 then step(n.x, n.y) end
        if n.click then
            click()
        elseif n.back then
            leave()
        elseif n.ok then
            push(p.at)
        end
    end
    function p.leave() settings:listen(nil) end
    function p.draw(a)
        local z = B.zoom()
        local cell, gap = 76 * z, 10 * z
        local w = math.min(wide * (cell + gap) - gap + 100 * z, ui.width - 80)
        cell = (w - 100 * z + gap) / wide - gap
        local top = (if o.text then 172 else 142) * z
        local h = top + (rows + 1) * (cell * 0.8 + gap) + 44 * z
        local x, y = (ui.width - w) / 2, (1080 - h) / 2 + 12 * (1 - a)
        D.box(x, y, w, h, a)
        B.text(ui.width / 2, y + 40 * z, o.title, 23 * z, { align = 0.5, a = a, max = w - 60 })
        if o.text then
            B.text(ui.width / 2, y + 74 * z, o.text, 15 * z, { align = 0.5, a = a, color = "dim", max = w - 60 })
        end
        -- Die Zeile mit einem Strich, der blinkt
        local line = y + top - 48 * z
        ui:rect(x + 50 * z, line - 25 * z, w - 100 * z, 50 * z, B.col("text", 0.07 * a), B.look.round)
        local wrote = B.text(ui.width / 2, line, p.value, 26 * z, { align = 0.5, a = a, max = w - 150 * z })
        if B.t % 1 < 0.6 then
            ui:rect(ui.width / 2 + math.min(wrote, w - 150 * z) / 2 + 4, line - 15 * z, 2, 30 * z, B.col("accent", a))
        end
        for i, f in fields do
            local cw, cx, cy = cell, nil, nil
            if i > signs then
                cw = (w - 100 * z - gap) / 2
                cx = x + 50 * z + (i - signs - 1) * (cw + gap)
                cy = y + top + rows * (cell * 0.8 + gap)
            else
                cx = x + 50 * z + (i - 1) % wide * (cell + gap)
                cy = y + top + (i - 1) // wide * (cell * 0.8 + gap)
            end
            local on, ch = i == p.at, cell * 0.8
            ui:rect(cx, cy, cw, ch, if on then B.col("accent", a) else B.col("text", 0.08 * a), B.look.round)
            local label = if i > signs then B.say(f) else f
            local o2 = { align = 0.5, a = a, color = if on then "shade" else "text", max = cw - 12, shadow = 0 }
            B.text(cx + cw / 2, cy + ch / 2, label, (if i > signs then 18 else 24) * z, o2)
            boxes[i] = { cx, cy, cw, ch }
        end
    end
    return B.push(p)
end

return E

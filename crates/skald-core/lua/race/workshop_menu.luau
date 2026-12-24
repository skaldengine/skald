-- Die Werkstatt als Menü: Teile nach ihrer Stelle, darunter die Regler. Jede Zeile sagt, was sie an Punkten bringt.
local menu = require("skald/menu")

local function points(n) return if n > 0 then "+" .. n elseif n < 0 then tostring(n) else "±0" end
-- Ein Wert so, wie er neben dem Regler steht
local function shown(s, v)
    if not v then return "as built" end
    if s.how == "scale" then return string.format("%+.0f %%", (v - 1) * 100) end
    local digits = if s.step < 0.1 then 2 elseif s.step < 1 then 1 else 0
    return string.format(`%.{digits}f`, v) .. (if s.unit then " " .. s.unit else "")
end

-- o: { back = f, changed = f }. `changed` nach jedem Umbau, etwa um eine Runde für ungültig zu erklären
return function(shop, car, o)
    o = o or {}
    local make = car.make
    local rows, main = {}, nil
    local function done()
        shop.apply(car)
        if o.changed then o.changed() end
        main.fill()
    end
    -- Eine Liste, die unter der nächsten liegen bleibt: Zurück führt wieder zu ihr
    local function page(p)
        function p.show(at)
            p.fill()
            local list = { title = p.title, values = p.values, value = at, back = p.back }
            p.now = list
            list.closed = function() p.now = nil end
            list.pick = function(v)
                p.show(v)
                p.pick(v)
            end
            menu.pick(list)
        end
        return p
    end

    local function parts(slot)
        local p = page({ values = {} })
        function p.fill()
            table.clear(p.values)
            local base = shop.rate(make)
            local any = false
            for _, x in shop.list(make) do
                if x.part.slot ~= slot then continue end
                local gain = if x.fitted then "fitted" else points(shop.rate(make, x.part.name).points - base.points)
                local price = if x.owned then "" else `   {x.part.price}`
                any = any or x.fitted
                local label = `{x.part.title}   {gain}{price}`
                table.insert(p.values, { value = x.part.name, label = label, missing = x.missing })
            end
            table.insert(p.values, 1, { value = "", label = if any then "As built" else "As built   fitted" })
            p.title = `{slot}   {shop.money()}`
            if p.now then p.now.title = p.title end
        end
        function p.pick(name)
            if name == "" then shop.remove(make, slot) else shop.fit(make, name) end
            done()
            p.fill()
        end
        p.show()
    end
    local function dial(d)
        local s, values = d.slider, { { value = false, label = "as built" } }
        for i = 0, math.floor((s.to - s.from) / s.step + 0.5) do
            local v = math.min(s.from + i * s.step, s.to)
            table.insert(values, { value = v, label = shown(s, v) })
        end
        local at = false
        for _, v in values do
            if v.value and d.value and math.abs(v.value - d.value) < s.step * 0.5 then at = v.value end
        end
        menu.pick({ title = s.title, values = values, value = at, pick = function(v)
            shop.tune(make, s.name, v or nil)
            done()
        end })
    end

    main = page({ values = {}, back = o.back })
    function main.fill()
        table.clear(main.values)
        rows = {}
        local r, slots = shop.rate(make), {}
        local function add(label, f, missing)
            table.insert(rows, f)
            table.insert(main.values, { value = #rows, label = label, missing = missing })
        end
        for _, x in shop.list(make) do
            local slot = x.part.slot
            if x.fitted or slots[slot] == nil then slots[slot] = if x.fitted then x.part.title else false end
        end
        for _, x in shop.list(make) do
            local slot = x.part.slot
            if slots[slot] == nil then continue end
            add(`{slot}   {slots[slot] or "as built"}`, function() parts(slot) end)
            slots[slot] = nil
        end
        for _, d in shop.dials(make) do
            add(`{d.slider.title}   {shown(d.slider, d.value)}`, function() dial(d) end, d.missing)
        end
        local speed = string.format("%.0f km/h", r.top * 3.6)
        main.title = `{car.title}   {r.class} {r.points}   {string.format("%.0f", r.kw)} kW   {speed}`
        if main.now then main.now.title = main.title end
    end
    function main.pick(i) rows[i]() end
    main.show()
end

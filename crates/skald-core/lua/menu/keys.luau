local B = require("skald/menu/base")
local G = require("skald/glyphs")
local D = require("skald/menu/dialog")
local C = require("skald/menu/calibrate")
local K = {}

local ALL = { { "keys", 1 }, { "keys", 2 }, { "pad", 1 }, { "pad", 2 } }
local WHEEL = { { "wheel", 1 }, { "wheel", 2 } }
local CELLS = ALL
local PRESS = { keys = "press_key", pad = "press_pad", wheel = "press_wheel" }
local NAME = { keys = "keyboard", pad = "controller", wheel = "steering_wheel" }
local PATIENCE = 6

function K.rows(t)
    G.forget()
    CELLS = if settings.pads then table.clone(ALL) else { ALL[1], ALL[2] }
    if settings.wheel then table.move(WHEEL, 1, 2, #CELLS + 1, CELLS) end
    local rows, group = {}, nil
    local list = {}
    for i, a in settings:actions() do
        if not a.fixed then table.insert(list, { a = a, i = i }) end
    end
    local order = {}
    for _, e in list do
        if not order[e.a.group] then order[e.a.group] = e.i end
    end
    table.sort(list, function(p, q)
        local g, h = order[p.a.group], order[q.a.group]
        return if g ~= h then g < h else p.i < q.i
    end)
    for _, e in list do
        if e.a.group ~= group then
            group = e.a.group
            table.insert(rows, { head = e.a.group_label })
        end
        table.insert(rows, { action = e.a })
    end
    if settings.wheel then table.insert(rows, { calibrate = true }) end
    table.insert(rows, { all = true })
    t.cell = t.cell or (if (B.device() or (if input.pad then "pad" else "keys")) == "pad" then 3 else 1)
    t.cell = math.min(t.cell, #CELLS)
    t.at = clamp(t.at, 1, #rows)
    if rows[t.at].head then
        t.at += 1
    end
    return rows
end

function K.reset()
    for _, a in settings:actions() do
        settings:reset_keys(a.name, "keys")
        settings:reset_keys(a.name, "pad")
        settings:reset_keys(a.name, "wheel")
    end
    emit("setting", { key = "keys" })
end

local function changed()
    B.sound("change")
    emit("setting", { key = "keys" })
end

local function assign(a, device, slot, key)
    local function bind()
        settings:bind(a.name, device, slot, key)
        changed()
    end
    local clash = settings:clashes(a.name, device, key)[1]
    if not clash then return bind() end
    local other = clash.action
    for _, b in settings:actions() do
        if b.name == clash.action then other = b.label end
    end
    local mine = a[device][slot]
    D.ask({
        title = settings:key_name(key, device),
        text = string.format(B.say("clash"), settings:key_name(key, device), other),
        choices = {
            {
                B.say("swap"),
                function()
                    if mine then
                        settings:bind(clash.action, device, clash.slot, mine)
                    else
                        settings:unbind(clash.action, device, clash.slot)
                    end
                    bind()
                end,
            },
            { B.say("both"), bind },
            { B.say("cancel") },
        },
    })
end

local function capture(a, device, slot)
    local p = { raw = true, t = 0 }
    settings:listen(device)
    function p.update(_, dt)
        p.t += dt
        local key = settings:heard()
        if key then
            B.pop(p)
            if key ~= "" then assign(a, device, slot, key) end
        elseif p.t > PATIENCE then
            B.pop(p)
        end
    end
    function p.leave() settings:listen(nil) end
    function p.draw(k)
        ui:rect(0, 0, ui.width, 1080, B.col("shade", 0.80 * k))
        local x = ui.width / 2
        B.text(x, 470, B.say(PRESS[device]), 38, { align = 0.5, a = k })
        B.text(x, 532, string.format(B.say("for_action"), a.label), 20, { align = 0.5, a = k, color = "accent" })
        local left = math.ceil(PATIENCE - p.t)
        B.text(x, 660, string.format(B.say("cancel_hint"), left), 15, { align = 0.5, a = 0.8 * k, color = "dim" })
        ui:ring(x, 604, 17, 3, 1, B.col("text", 0.12 * k))
        ui:ring(x, 604, 17, 3, clamp(1 - p.t / PATIENCE, 0, 1), B.col("accent", k))
    end
    B.push(p)
end

local function ok(t, page)
    local r = t.rows[t.at]
    B.sound("ok")
    if r.all then
        page:reset_page()
    elseif r.calibrate then
        C.open()
    elseif r.action then
        capture(r.action, CELLS[t.cell][1], CELLS[t.cell][2])
    end
end

function K.step(t, n, page)
    if n.wheel ~= 0 then
        t.top -= n.wheel * 1.5
        t.free = true
    end
    if n.y ~= 0 then
        repeat
            t.at = (t.at - 1 + n.y) % #t.rows + 1
        until not t.rows[t.at].head
        t.free = false
        B.sound("move")
    end
    if n.x ~= 0 then
        t.cell = clamp(t.cell + n.x, 1, #CELLS)
        B.sound("move")
    end
    local r = t.rows[t.at]
    if n.ok then return ok(t, page) end
    if not r.action then return end
    local device, slot = CELLS[t.cell][1], CELLS[t.cell][2]
    if n.reset then
        settings:reset_keys(r.action.name, device)
        changed()
    elseif n.more and r.action[device][slot] then
        settings:unbind(r.action.name, device, slot)
        changed()
    end
end

local function cells(t, i, r, x, y, w, row, a, page)
    local side = w * 0.62
    local cw = side / #CELLS
    for c, cell in CELLS do
        local cx = x + w - side + (c - 1) * cw
        local here = i == t.at and c == t.cell
        local key = r.action[cell[1]][cell[2]]
        local bg = if here then B.col("accent", 0.85 * a) else B.col("text", 0.055 * a)
        ui:rect(cx + 3, y - row / 2 + 4, cw - 6, row - 8, bg, B.look.round)
        if key then
            local h = row * 0.62
            local gw = G.width(key, h)
            h *= math.min(1, (cw - 22) / gw)
            G.draw(key, cx + (cw - G.width(key, h)) / 2, y, h, a)
        else
            ui:rect(cx + cw / 2 - 7, y - 1, 14, 2, B.col(if here then "shade" else "text", 0.3 * a), 1)
        end
        B.spot(cx, y - row / 2, cw, row, {
            over = function() t.at, t.cell, t.free = i, c, true end,
            click = function() ok(t, page) end,
        })
    end
end

function K.draw(t, x, w, rx, rw, a, window, foot)
    local z = math.min(B.zoom(), 1.3)
    local row = 50 * z
    local fit, most = window(t, #t.rows, row)
    local page = B.stack[1]
    for _, p in B.stack do
        if p.full then page = p end
    end
    for i, r in t.rows do
        local k = i - 1 - t.shown
        if k <= -1 or k >= fit then continue end
        local edge = clamp(1 + math.min(k, fit - 1 - k), 0, 1)
        local y, ra = 218 + (k + 0.5) * row, a * edge * edge
        if r.head then
            B.text(x + 22, y + 6, r.head, 14 * z, { a = ra, color = "accent", spacing = 0.14 })
            continue
        end
        local on = i == t.at
        if on then
            local c, faint = B.col("accent", 0.16 * ra), B.col("accent", 0.02 * ra)
            ui:gradient(x, y - row / 2 + 2, w, row - 4, c, faint, false)
        end
        local style = { a = ra, color = if on then "text" else "dim", max = w * 0.36 }
        local own = if r.all then "reset_all" elseif r.calibrate then "calibrate" else nil
        B.text(x + 22, y, if own then B.say(own) else r.action.label, 17 * z, style)
        if own then
            B.spot(x, y - row / 2, w, row, {
                over = function() t.at, t.free = i, true end,
                click = function() ok(t, page) end,
            })
        else
            cells(t, i, r, x + 22, y, w - 34, row, ra, page)
        end
    end
    if most > 0 then D.bar(x + w + 8, 222, 760, t.shown, fit, #t.rows, a) end
    K.side(t.rows[t.at], CELLS[t.cell][1], rx, rw, a)
    if t.rows[t.at].action then
        table.insert(foot, 1, { "menu_reset", B.say("reset") })
        table.insert(foot, 1, { "menu_more", B.say("clear") })
    end
    table.insert(foot, 1, { "menu_ok", B.say(if t.rows[t.at].action then "change" else "select") })
end

function K.side(r, device, x, w, a)
    if not r.action then return end
    B.text(x, 240, r.action.label, 23, { a = a, max = w })
    ui:rect(x, 267, 46, 2, B.col("accent", 0.9 * a), 1)
    local y = 320
    local shown = if settings.pads then { "keys", "pad" } else { "keys" }
    if settings.wheel then table.insert(shown, "wheel") end
    for _, d in shown do
        local k = if d == device then 1 else 0.45
        B.text(x, y, B.say(NAME[d]), 15, { a = a * k, color = "dim" })
        y += 54
        local at = x
        for _, key in r.action[d] do
            local gw = G.width(key, 50)
            if at + gw > x + w then
                at, y = x, y + 64
            end
            at += G.draw(key, at, y, 50, a * k) + 16
        end
        if #r.action[d] == 0 then B.text(x, y, B.say("none"), 17, { a = 0.6 * a * k, color = "dim" }) end
        y += 74
    end
end

return K

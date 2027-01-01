local B = require("skald/menu/base")
local G = require("skald/glyphs")
local D = require("skald/menu/dialog")
local R = require("skald/menu/row")
local P = require("skald/menu/detail")
local K = require("skald/menu/keys")
local TOP, BOTTOM = 218, 986

local S = {}
S.__index = S

function S.pick(keys)
    local all, out = {}, {}
    for _, r in settings:list() do
        all[r.key] = r
    end
    for _, k in keys do
        settings:get(k)
        local r = all[k]
        if r and not (k == "game.language" and #r.values < 3) then table.insert(out, r) end
    end
    return out
end

function S.tabs(wanted)
    local out = {}
    for _, g in settings:groups() do
        if not g.empty and (not wanted or table.find(wanted, g.name)) then
            table.insert(out, { name = g.name, label = g.label, at = 1, top = 0 })
        end
        if g.name == "controls" and (not wanted or table.find(wanted, "keys")) then
            table.insert(out, { name = "keys", label = B.say("keys"), at = 1, top = 0, keys = true })
        end
    end
    return out
end

function S.open(o)
    o = o or {}
    local p = setmetatable({ full = true, blur = 1, live = o.live, by = o.by, tab = 1, x = 0, tabs = {} }, S)
    p.on_close, p.title, p.wanted, p.wheel = o.closed, o.title, o.tabs, settings.wheel
    if o.only then p.tabs = { { name = "only", only = o.only, at = 1, top = 0 } } end
    if not o.only then
        p.tabs = S.tabs(o.tabs)
        if #p.tabs == 0 then p.tabs = S.tabs() end
    end
    for i, t in p.tabs do
        if t.name == o.tab then p.tab = i end
    end
    p:load()
    p.unhook = on("setting", function() p.stale = true end)
    p.update = function(n, dt) p:step(n, dt) end
    p.draw = function(a) p:show(a) end
    p.leave = function()
        p.unhook()
        if p.on_close then p.on_close() end
    end
    return B.push(p)
end

function S:renew()
    local now = self.tabs[self.tab].name
    local tabs, old = S.tabs(self.wanted), {}
    for _, t in self.tabs do
        old[t.name] = t
    end
    if #tabs == 0 then tabs = S.tabs() end
    self.tabs, self.tab = tabs, 1
    for i, t in tabs do
        tabs[i] = old[t.name] or t
        if t.name == now then self.tab = i end
    end
end

function S:load()
    self.stale = false
    local t = self.tabs[self.tab]
    for _, g in settings:groups() do
        for _, k in self.tabs do
            if k.name == g.name then k.label = g.label end
            if k.keys then k.label = B.say("keys") end
        end
    end
    if t.keys then
        t.rows = K.rows(t)
        return
    end
    local old = {}
    for _, r in t.rows or {} do
        old[r.key] = r
    end
    t.rows = if t.only then S.pick(t.only) else settings:list(t.name)
    for i, r in t.rows do
        local o = old[r.key]
        if o then
            r.k, r.on = o.k, o.on
        end
        r.hover = function() t.at, t.free = i, true end
    end
    t.at = clamp(t.at, 1, math.max(1, #t.rows))
end

function S:go_tab(d)
    if #self.tabs < 2 then return end
    self.tab = (self.tab - 1 + d) % #self.tabs + 1
    self.slide = 1
    B.sound("move")
    self:load()
end

function S:close()
    B.sound("back")
    B.pop(self)
end

function S:reset_page()
    local t = self.tabs[self.tab]
    local function yes()
        if t.keys then K.reset() else settings:reset(t.name) end
    end
    D.ask({
        title = B.say("reset_ask"),
        text = t.label,
        at = 2,
        choices = { { B.say("yes"), yes }, { B.say("no") } },
    })
end

function S:step(n, dt)
    if self.wheel ~= settings.wheel then
        self.wheel = settings.wheel
        if not self.tabs[1].only then self:renew() end
        self.stale = true
    end
    if self.stale then self:load() end
    self.slide = damp(self.slide or 0, 0, 12, dt)
    local t = self.tabs[self.tab]
    if n.back or n.pause then return self:close() end
    if n.prev then return self:go_tab(-1) end
    if n.next then return self:go_tab(1) end
    if t.keys then
        K.step(t, n, self)
        return
    end
    if #t.rows == 0 then return end
    if n.wheel ~= 0 then
        t.top -= n.wheel * 1.5
        t.free = true
    end
    if n.y ~= 0 then
        t.at = (t.at - 1 + n.y) % #t.rows + 1
        t.free = false
        B.sound("move")
    end
    local o = t.rows[t.at]
    if n.x ~= 0 then R.step(o, n.x, n.fast) end
    if n.ok then R.ok(o) end
    if n.reset and o.chosen then R.reset(o) end
    if n.more and not t.only then
        if t.name == "graphics" then settings:detect() else self:reset_page() end
    end
end

function S.window(t, count, row)
    local fit = math.floor((BOTTOM - TOP) / row)
    local most = math.max(0, count - fit)
    if not t.free then
        local low, high = t.at - fit + (if t.at < count then 1 else 0), t.at - (if t.at > 1 then 2 else 1)
        t.top = clamp(t.top, low, high)
    end
    t.top = clamp(t.top, 0, most)
    t.shown = damp(t.shown or t.top, t.top, 16, time.real_dt)
    if math.abs(t.shown - t.top) < 0.01 then
        t.shown = t.top
    end
    return fit, most
end

function S:head(x, w, a)
    local only = self.tabs[1].only
    local title = self.title or B.say(if only then "welcome" else "settings")
    B.text(x, 84, title, 34, { a = a, spacing = 0.1, max = w })
    if only then
        ui:rect(x, 187, w, 1, B.col("text", 0.13 * a))
        return
    end
    local size, gap = 17, 44
    local all = -gap
    for _, t in self.tabs do
        all += ui:measure(t.label, size, size * 0.04) + gap
    end
    local k = math.min(1, (w - 110) / all)
    size, gap = size * k, gap * k
    local at = x + 52
    G.action("menu_prev", x, 158, 30, 0.9 * a, B.device())
    for i, t in self.tabs do
        local tw = ui:measure(t.label, size, size * 0.04)
        local here = i == self.tab
        B.text(at, 158, t.label, size, { a = a, color = if here then "accent" else "dim" })
        if here then
            self.line_x = damp(self.line_x or at, at, 16, time.real_dt)
            self.line_w = damp(self.line_w or tw, tw, 16, time.real_dt)
        end
        local function open()
            if i ~= self.tab then self:go_tab(i - self.tab) end
        end
        B.spot(at - gap / 2, 134, tw + gap, 50, { click = open })
        at += tw + gap
    end
    G.action("menu_next", at - gap + 22, 158, 30, 0.9 * a, B.device())
    ui:rect(x, 187, w, 1, B.col("text", 0.13 * a))
    ui:rect(self.line_x or x, 185.5, self.line_w or 0, 3, B.col("accent", a), 1.5)
end

function S:show(a)
    local w = math.min(1660, ui.width - 120)
    local x = (ui.width - w) / 2
    ui:rect(0, 0, ui.width, 1080, B.col("shade", 0.74 * a))
    ui:gradient(0, 0, ui.width, 240, B.col("shade", 0.7 * a), B.col("shade", 0), true)
    self:head(x, w, a)
    local t = self.tabs[self.tab]
    local left = w * 0.6
    local rx, rw = x + left + 70, w - left - 70
    local la = a * (1 - (self.slide or 0))
    ui:rect(rx - 36, TOP, 1, BOTTOM - TOP, B.col("text", 0.10 * a))
    local foot = { { "menu_back", B.say(if t.only then "done" else "back"), function() self:close() end } }
    if t.keys then
        K.draw(t, x, w * 0.6, rx, rw, la, S.window, foot)
    else
        self:list(t, x + 22, left - 40, la)
        local o = t.rows[t.at]
        if o then
            P.draw(self, o, rx, TOP + 22, rw, la)
            self:foot(t, o, foot)
        end
        if t.name == "graphics" or t.name == "picture" or t.name == "display" then P.stats(rx, BOTTOM - 116, rw, a) end
    end
    local free = D.foot(foot, x + w, 1032, a) - x
    if B.look.version and world.version ~= "" and free > 60 then
        B.text(x, 1032, world.version, 15, { a = 0.6 * a, color = "dim", max = free })
    end
end

function S:list(t, x, w, a)
    local row = 54 * math.min(B.zoom(), 1.3)
    local fit, most = S.window(t, #t.rows, row)
    for i, o in t.rows do
        local k = i - 1 - t.shown
        if k > -1 and k < fit then
            local edge = clamp(1 + math.min(k, fit - 1 - k), 0, 1)
            R.draw(o, x, TOP + (k + 0.5) * row, w, row, math.min(B.zoom(), 1.3), a * edge * edge, i == t.at)
        end
    end
    if most > 0 then D.bar(x + w + 26, TOP + 4, BOTTOM - TOP - 8, t.shown, fit, #t.rows, a) end
end

function S:foot(t, o, foot)
    if t.name == "graphics" then
        local busy = settings:stats().measuring
        local text = B.say(if busy then "measuring" else "measure")
        table.insert(foot, 1, { "menu_more", text, function() settings:detect() end })
    elseif not t.only then
        table.insert(foot, 1, { "menu_more", B.say("reset_all"), function() self:reset_page() end })
    end
    if o.chosen then table.insert(foot, 1, { "menu_reset", B.say("reset"), function() R.reset(o) end }) end
    if o.kind ~= "slider" and not o.blocked then table.insert(foot, 1, { "menu_ok", B.say("change") }) end
end

return S

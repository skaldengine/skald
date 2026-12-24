-- Hinweise, die lehren, wie das Spiel geht, aus hints.toml: Jeder erscheint, wenn er gebraucht wird, und geht, sobald
-- der Spieler getan hat, was dasteht. Danach kommt er nicht wieder, auch nicht in einem neuen
-- Spiel (im Profil gemerkt).
local logic = require("skald/logic")
local U = require("skald/ui")
local M = require("skald/motion")
local C = U.color
-- corner: Ecke der Tafel, y: Abstand von oben, wenn sie links oder rechts steht
local H = { on = true, corner = "left", w = 400, margin = 56 }
local list, waiting = {}, {}
for _, id in _story("hint") do
    local d = _story("hint", id)
    list[id] = d
    table.insert(waiting, id)
end
table.sort(waiting, function(a, b)
    if list[a].order ~= list[b].order then return list[a].order < list[b].order end
    return a < b
end)
local learnt, here = _saves.kept("hints") or {}, store._hints or {}
-- Was gerade dasteht: { id, d, t = Sekunden zu sehen, times, over = seit wann erledigt }
local now, queue, since = nil, {}, {}

local function need(id) return list[id] or error(`hints.toml has no hint '{id}'`, 3) end
function H.known(id) return if need(id).again then here[id] == true else learnt[id] == true end
local function learn(id)
    if need(id).again then
        here[id] = true
        store._hints = here
    else
        learnt[id] = true
        _saves.keep("hints", learnt)
    end
end
function H.show(id)
    if H.known(id) or now and now.id == id or table.find(queue, id) then return end
    table.insert(queue, id)
end
-- Der Spieler kann es: Der Hinweis geht oder kommt gar nicht erst
function H.done(id)
    if H.known(id) then return end
    learn(id)
    if now and now.id == id then now.over = M.now end
    local i = table.find(queue, id)
    if i then table.remove(queue, i) end
    emit("hint", { id = id, done = true })
end
-- Alle wieder von vorn, etwa für einen Punkt im Menü
function H.forget()
    learnt, here = {}, {}
    _saves.keep("hints", nil)
    store._hints = nil
end
function H.shown() return if now and not now.over then now.id else nil end
logic.add("hint", H.show)
logic.add("knows_hint", H.known)

local function busy()
    local story, D = require("skald/story"), require("skald/dialogue")
    return D.active or story.active or U.busy()
end
local look = 0
on_tick(function(dt, real)
    if not H.on then return end
    look -= real
    if look <= 0 then
        look = 0.25
        for _, id in waiting do
            local d = list[id]
            if H.known(id) or not d.when then continue end
            local ok = logic.check(d.when, "hints.toml, '" .. id .. "'")
            since[id] = if ok then (since[id] or 0) + (if since[id] then 0.25 else 0) else nil
            if ok and since[id] >= d.after then H.show(id) end
            -- Wer es schon tut, bevor es dasteht, braucht es nicht
            if ok and d.done and logic.check(d.done, "hints.toml, '" .. id .. "'") then H.done(id) end
        end
    end
    if not now then
        if #queue == 0 or busy() then return end
        local id = table.remove(queue, 1)
        now = { id = id, d = list[id], t = 0, times = 0 }
        emit("hint", { id = id, done = false })
    end
    if now.over then
        if M.now - now.over > 0.9 then now = nil end
        return
    end
    if busy() then return end
    local d = now.d
    now.t += real
    if d.action and input:pressed(d.action) then
        now.times += 1
        if now.times >= (d.times or 1) then return H.done(now.id) end
    end
    if d.done and logic.check(d.done, "hints.toml, '" .. now.id .. "'") then return H.done(now.id) end
    -- Ohne Aufgabe geht er, wenn man ihn gelesen hat
    local secs = d.secs or if not d.action and not d.done then 8 else nil
    if secs and now.t > secs then H.done(now.id) end
end, 70)
on_draw(function()
    if not now then return end
    local d, over = now.d, now.over
    local k = M.spring("hint." .. now.id, if busy() or over and M.now - over > 0.45 then 0 else 1, 11, 0) * world.fade
    if k < 0.01 then return end
    local row = U.row({ w = "grow", gap = 18, align = "center" })
    local icon = if over then "check" else d.icon
    if icon then table.insert(row, U.icon({ icon = icon, size = 34, color = if over then C.good else C.accent })) end
    local text = U.column({ w = "grow", gap = 6 })
    local title = tr("hint." .. now.id .. ".title", nil, d.title)
    if title ~= "" then table.insert(text, U.text(title, "small", { w = "grow", size = 19, color = C.accent })) end
    local say = tr("hint." .. now.id .. ".text", logic.lookup, d.text)
    table.insert(text, U.text(say, "body", { w = "grow", size = 18, color = C.text }))
    -- Mehrmals drücken: wie oft noch
    if (d.times or 1) > 1 and d.action then
        table.insert(text, U.bar({ w = 120, h = 5, value = now.times / d.times }))
    end
    table.insert(row, text)
    local box = U.panel({ w = H.w, pad = { 18, 22 }, row })
    local side = if string.find(H.corner, "right") then 1 elseif string.find(H.corner, "left") then -1 else 0
    if ui.rtl then side = -side end
    box.alpha, box.dx, box.dy = k, (1 - k) * 40 * side, if side == 0 then (1 - k) * 20 else 0
    U.draw(box, { anchor = H.corner, margin = H.margin, layer = "hint" })
end, 24)

return H

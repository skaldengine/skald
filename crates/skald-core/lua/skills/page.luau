-- Fähigkeiten als Baum: Was eine andere braucht, steht unter ihr, mit einer Linie dazwischen. Rechts das Gewählte.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local M = require("skald/motion")
local act = require("skald/act")
local skills = require("skald/skills")
local C = U.color
local X = { group = nil }
local HIGH, WIDE, DEEP, TILE = 600, 128, 132, 76

-- Wo jede steht: Zeile nach der längsten Kette davor, Spalte möglichst unter dem, was sie braucht
local plan = nil
local function layout(list)
    if plan then return plan end
    local by, at = {}, {}
    for _, s in list do
        by[s.id] = s
    end
    local function deep(id, seen)
        local s, d = by[id], 0
        if not s or seen[id] then return -1 end
        seen[id] = true
        for _, n in s.needs do
            -- Aus einer anderen Gruppe zieht keine Linie
            if by[n] and by[n].group == s.group then d = math.max(d, deep(n, seen) + 1) end
        end
        seen[id] = nil
        return d
    end
    local groups, order = {}, {}
    for _, s in list do
        local g = groups[s.group]
        if not g then
            g = { name = s.group, rows = {}, cols = 1, deep = 1 }
            groups[s.group] = g
            table.insert(order, g)
        end
        local r = deep(s.id, {})
        g.rows[r] = g.rows[r] or {}
        table.insert(g.rows[r], s.id)
        g.deep = math.max(g.deep, r + 1)
    end
    for _, g in order do
        for r = 0, g.deep - 1 do
            local taken = {}
            for i, id in g.rows[r] or {} do
                local sum, n = 0, 0
                for _, p in by[id].needs do
                    if at[p] and at[p].g == g then
                        sum += at[p].col
                        n += 1
                    end
                end
                local want = if n > 0 then math.floor(sum / n + 0.5) else i - 1
                local col = want
                -- Besetzt: abwechselnd rechts und links davon
                local step = 1
                while taken[col] or col < 0 do
                    col = if step % 2 == 1 then want + (step + 1) // 2 else want - step // 2
                    step += 1
                end
                taken[col] = true
                at[id] = { g = g, row = r, col = col }
                g.cols = math.max(g.cols, col + 1)
            end
        end
    end
    plan = { at = at, groups = order }
    return plan
end
-- Eine Gruppe als Baum
local function tree(g, list, at)
    local top = if g.name ~= "" then 40 else 0
    local n = { w = g.cols * WIDE, h = top + g.deep * DEEP - 26 }
    if g.name ~= "" then
        local name = tr("ui.group_" .. g.name, nil, g.name)
        table.insert(n, U.text(name, "caption", { w = n.w, align = "center" }))
    end
    local by = {}
    for _, s in list do
        by[s.id] = s
    end
    table.insert(n, U.custom({
        w = "grow",
        h = "grow",
        draw = function(x, y)
            for _, s in list do
                local a = at[s.id]
                if a.g ~= g then continue end
                for _, p in s.needs do
                    local b = at[p]
                    if not b or b.g ~= g then continue end
                    local on = by[p].level > 0
                    local k = M.spring("skill.line." .. s.id .. p, if on then 1 else 0, 6)
                    local c = M.mix(C.faint, U.faded(C.accent, 0.75), k)
                    local fx, fy = x + (b.col + 0.5) * WIDE, y + top + b.row * DEEP + TILE + 24
                    local tx, ty = x + (a.col + 0.5) * WIDE, y + top + a.row * DEEP - 4
                    local mid = (fy + ty) / 2
                    -- Rechtwinklig: hinunter, hinüber, hinunter
                    ui:line(fx, fy, fx, mid, 2, c)
                    if fx ~= tx then ui:line(fx, mid, tx, mid, 2, c) end
                    ui:line(tx, mid, tx, ty, 2, c)
                end
            end
        end,
    }))
    for _, s in list do
        local a = at[s.id]
        if a.g ~= g then continue end
        local left, up = a.col * WIDE, top + a.row * DEEP
        local learnt = s.level > 0
        local tile = P.tile({
            id = s.id,
            icon = s.icon,
            off = not learnt and not s.can,
            mark = if s.levels > 1 then `{s.level}/{s.levels}` else nil,
            worn = learnt and s.levels == 1,
        }, { id = "skill_" .. s.id, size = TILE, on = function() act.ask("learn", s.id) end })
        tile.left, tile.top = left + (WIDE - TILE) / 2, up
        if learnt then
            tile.fill, tile.line = U.faded(C.accent, 0.14), U.faded(C.accent, 0.7)
        elseif s.can then
            -- Was man jetzt lernen könnte, atmet leise
            tile.line = U.faded(C.accent, 0.45 + 0.25 * math.sin(M.now * 3))
        end
        table.insert(n, tile)
        table.insert(n, U.text(s.name, "small", {
            left = left,
            top = up + TILE + 6,
            w = WIDE,
            align = "center",
            size = 13,
            wrap = false,
            color = if learnt then C.text else C.dim,
        }))
    end
    return U.stack(n)
end
local function about(s)
    local rows = {
        U.icon({ icon = s.icon, size = 60, color = if s.level > 0 then C.accent else C.dim }),
        U.text(s.name, "heading", { w = "grow" }),
    }
    if s.levels > 1 then
        table.insert(rows, U.text(`{tr("ui.rank", nil, "Rank")} {s.level} / {s.levels}`, "caption"))
    end
    if s.text ~= "" then table.insert(rows, U.text(s.text, "body", { w = "grow", size = 18 })) end
    local names = {}
    for n in s.stats do
        table.insert(names, n)
    end
    table.sort(names)
    for _, n in names do
        local more = if s.level < s.levels then s.stats[n] else nil
        table.insert(rows, P.value(tr("ui.stat_" .. n, nil, n), P.number(s.stats[n] * s.level), more))
    end
    if s.level >= s.levels then
        table.insert(rows, U.text(act.why("full"), "small", { color = C.accent }))
        return rows
    end
    table.insert(rows, P.value(tr("ui.cost", nil, "Cost"), tostring(s.cost)))
    if s.from > 1 then table.insert(rows, P.value(tr("ui.from_level", nil, "From level"), tostring(s.from))) end
    if s.can then
        table.insert(rows, U.hint("menu_ok", tr("ui.learn", nil, "Learn")))
    else
        local why = act.why(s.why)
        if s.why == "skill" then
            local names = {}
            for _, n in s.needs do
                if skills.level(n) == 0 then table.insert(names, skills.name(n)) end
            end
            why ..= ": " .. table.concat(names, ", ")
        end
        table.insert(rows, U.text(why, "small", { w = "grow", color = C.bad }))
    end
    return rows
end
function X.body(page)
    local list = skills.list()
    local where = layout(list)
    local at, now = P.chosen(page), list[1]
    local wide = 0
    for _, s in list do
        if s.id == at then now = s end
    end
    for _, g in where.groups do
        wide += g.cols * WIDE + 24
    end
    local trees = U.row({ gap = 24 })
    local box = U.column({ w = 780, gap = 14 })
    -- Passen nicht alle nebeneinander, zeigt eine Reihe Knöpfe, welche Gruppe man sieht
    if wide > 780 then
        local names = {}
        for _, g in where.groups do
            table.insert(names, { g.name, tr("ui.group_" .. g.name, nil, g.name) })
        end
        X.group = X.group or names[1][1]
        table.insert(box, P.choice(names, X.group, function(g) X.group = g end, "group"))
    end
    for _, g in where.groups do
        if wide <= 780 or g.name == X.group then table.insert(trees, tree(g, list, where.at)) end
    end
    table.insert(box, U.scroll({ w = 780, h = HIGH - (if wide > 780 then 50 else 0), trees }))
    return U.row({ w = "grow", gap = 30, box, P.detail(about(now), "grow", HIGH) })
end
-- Punkte und Stufe, unten auf der Seite
function X.foot()
    local V = require("skald/level")
    local n = U.row({ gap = 16, align = "center" })
    table.insert(n, U.text(`{tr("ui.points", nil, "Points")}  <gold>{skills.points()}</>`, "small", { wrap = false }))
    if V.now() > 1 or V.xp() > 0 then
        local have, need = V.xp()
        table.insert(n, U.text(`{tr("ui.level", nil, "Level")}  <gold>{V.now()}</>`, "small", { wrap = false }))
        table.insert(n, U.bar({ w = 160, h = 6, value = V.share() }))
        if need > 0 then
            table.insert(n, U.text(`{math.floor(have)} / {need}`, "small", { wrap = false, color = C.dim }))
        end
    end
    return P.refusal() or n
end
function X.open()
    P.forget("skills")
    U.show("skills", function()
        return P.page({
            title = tr("ui.page_skills", nil, "Skills"),
            foot = X.foot(),
            hints = { { "menu_back", tr("ui.close", nil, "Close") } },
            X.body("skills"),
        })
    end, { modal = true, pause = act.send == nil, dim = 0.45, order = 20, rise = 18 })
end
function X.close() U.hide("skills") end

return X

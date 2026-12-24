-- Werkzeuge einer Fabrik für skald/builder: Bänder, Rohre, Schienen und Masten ziehen, Flächen leer räumen, Teile
-- unter dem Zeiger finden. Ein Spiel ruft sie nur, wenn es keinen skald/builder nimmt.
local L = { yaw = 0 }
local from = nil -- wo gerade gezogen wird
local BAD = v3(1, 0.32, 0.22)

-- Nichts mehr in der Hand
function L.drop() from = nil end
-- Der Zeiger ist weg: Wer inzwischen loslässt, baut nichts
function L.pause(V)
    if not input:down(V.keys.select) then from = nil end
end
-- Teil unter dem Zeiger, auch wenn es höher ist als sein Feld
function L.under(V)
    local x, y = V.pointer()
    if not x then return nil end
    local eye, dir = ui:ray(x, y)
    local id = eye and sim:pick(eye, dir)
    local kind = id and sim:kind(id)
    return if kind and table.find({ "belts", "arms", "machines", "links", "wagons" }, kind) then id else nil
end
-- Drücken, ziehen, loslassen: eine Linie. Nur klicken: ein einzelnes Stück. Gibt zurück, was am Zeiger stehen soll
function L.run(B, V, at, click)
    if input:pressed(B.keys.turn) then L.yaw = wrap(L.yaw + 90) end
    if click then from = at end
    local drawn = from ~= nil and dist(from, at) > sim.cell * 0.75
    local plan
    if drawn then
        local t = sim:run(B.what, { from, at }, { try = true, show = true })
        plan = { ok = t.ok, why = t.why, cost = t.cost, more = `{t.fits} pieces` }
    else
        local f = sim:fits(B.what, at, L.yaw)
        sim:ghost(B.what, f.pos, f.yaw, f.ok)
        plan = { ok = f.ok, why = f.why, cost = f.cost }
    end
    if not from or input:down(V.keys.select) then return plan end
    local done, why
    if drawn then
        local t = sim:run(B.what, { from, at })
        done, why = t.built, t.why
    else
        local id
        id, why = sim:build(B.what, at, L.yaw)
        done = id ~= nil or not why
    end
    from = nil
    if not done then B.say(why or "This does not fit") end
    return plan
end
-- Klicken nimmt das Teil unter dem Zeiger weg, ziehen alles in einem Viereck
function L.clear(B, V, at, click)
    if click then from = at end
    local wide = from ~= nil and dist(from, at) > sim.cell * 1.2
    local id = if wide then nil else L.under(V)
    V.pick(if id then { id } else {})
    if not wide then
        sim:draw({})
        if from and not input:down(V.keys.select) then
            from = nil
            if id then
                sim:demolish(id)
                V.pick({})
            end
        end
        return
    end
    local a, b = from, at
    local all = { a, v3(b.x, 0, a.z), b, v3(a.x, 0, b.z) }
    if input:down(V.keys.select) then
        sim:draw({ { line = { a, all[2], b, all[4], a }, width = 0.2 * sim.cell, color = BAD } })
        return
    end
    from = nil
    sim:draw({})
    sim:clear(all)
end
return L

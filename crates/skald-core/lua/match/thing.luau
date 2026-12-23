-- Wo das Ding ist, um das es geht, Fahne oder Ladung: es steht oder liegt an einer Stelle, oder es hängt auf dem
-- Rücken dessen, der es trägt. Nur Bild, die Regeln stehen in der Spielart.
-- hold: { at, rot, paint } = Lage am Rücken, Werkstoffe
local T = {}
setmetatable(T, {
    __call = function(_, g, i, model, pos, who, hold)
        if not model or model == "" or require("skald/shooter").quiet then return end
        g.things = g.things or {}
        local t = g.things[i]
        if not t or not t.e.alive then
            t = { e = world:spawn({ model = model, pos = pos or v3(), paint = hold.paint, glow = 1 }) }
            g.things[i] = t
        end
        if who and who.e.alive then
            if t.back ~= who.key then t.e:attach(who.e, "chest", hold.at, hold.rot) end
            t.back = who.key
            -- Wer durch die Augen des Trägers sieht, sieht weder ihn noch, was an ihm hängt
            t.e.visible = who.e.visible
            return
        end
        if t.back then
            t.e:detach()
            t.back = nil
        end
        t.e.visible = pos ~= nil
        if pos then t.e:teleport(pos, 0) end
    end,
})
function T.clear(g)
    for _, t in g.things or {} do
        if t.e.alive then t.e:remove() end
    end
    g.things = nil
end
return T

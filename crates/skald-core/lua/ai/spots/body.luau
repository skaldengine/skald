-- Was der Körper an einem Ort tut: Werkzeug in der Hand, Hinsetzen und Aufstehen, durch eine Haustür verschwinden
local B = {}

-- Nicht zu sehen, nicht im Weg, und er merkt nichts: im Haus, oder so weit weg, dass nur noch gerechnet wird
function B.hide(me)
    if me.hidden then return end
    local e = me.e
    me.hidden = true
    e:halt()
    e:senses(nil)
    e.visible, e.solid, e.hurtable, e.frozen = false, false, false, true
end
function B.show(me)
    local e = me.e
    -- Ging er mit seiner Zone, steht er im Spielstand unsichtbar: `skald/ai/keep` muss es noch wissen
    if not me.hidden or not e.alive then return end
    me.hidden = nil
    e.visible, e.frozen = true, false
    if me.gone then return end
    e.solid, e.hurtable = true, true
    e:senses(me.senses)
end

function B.drop(me)
    local t = me.tool
    me.tool = nil
    if t and t.alive then t:remove() end
end
local function take(me, s)
    B.drop(me)
    if (s.tool or "") == "" then return end
    me.tool = world:spawn({ model = s.tool, pos = me.e.pos })
    me.tool:attach(me.e, s.bone or "hand")
end

-- Anfangen. there: Er tat es schon, bevor jemand hinsah
function B.begin(me, s, there)
    if s.inside then
        B.hide(me)
        return
    end
    take(me, s)
    if (s.begin or "") ~= "" and not there then wait(me.e:play(s.begin, { fade = 0.25 })) end
    if (s.clip or "") ~= "" then me.e:play(s.clip, { fade = if there then 0 else 0.5, hold = true }) end
end
-- Aufhören, weil er fertig ist. Wer aufgeschreckt wird, überspringt das
function B.finish(me, s)
    if s.inside or (s.finish or "") == "" then return end
    wait(me.e:play(s.finish, { fade = 0.25 }))
end

return B

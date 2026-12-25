local B = {}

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

function B.begin(me, s, there)
    if s.inside then
        B.hide(me)
        return
    end
    take(me, s)
    if (s.begin or "") ~= "" and not there then wait(me.e:play(s.begin, { fade = 0.25 })) end
    if (s.clip or "") ~= "" then me.e:play(s.clip, { fade = if there then 0 else 0.5, hold = true }) end
end
function B.finish(me, s)
    if s.inside or (s.finish or "") == "" then return end
    wait(me.e:play(s.finish, { fade = 0.25 }))
end

return B

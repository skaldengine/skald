return function(U, v, f)
    local function thing(t, i)
        return U.button(nil, function() f.take(t, i) end, {
            id = t.id,
            more = function() f.look(t, i) end,
            other = function() f.drop(t, i) end,
            w = "grow",
            gap = 14,
            stay = true,
            disabled = t.locked,
            U.text(t.title, nil, { w = "grow" }),
            if t.many then U.text(`×{t.count}`, "small", { wrap = false }) else nil,
        })
    end
    return function()
        local now = v()
        local list = { w = "grow", gap = 8 }
        for i, t in now.things do
            table.insert(list, thing(t, i))
        end
        local lid = U.image({ image = "lid", h = 60, at = "center", valign = "center" })
        local dust = U.custom({ draw = f.dust, w = 120, h = 12, left = 8, top = 70 })
        return U.themed("page", {
            kind = "column",
            w = 900,
            pad = { 32, 46 },
            gap = 18,
            color = U.color.text,
            U.row({
                w = "grow",
                gap = 12,
                align = "center",
                U.icon({ icon = "bag", size = 28, color = U.color.accent }),
                U.text(`{now.owner}'s chest`, "heading", { w = "grow" }),
            }),
            U.stack({ w = "grow", h = 90, back = "wood", slice = 12, tint = { 1, 1, 1, 0.5 }, lid, dust }),
            U.scroll({ w = "grow", h = 240, U.column(list) }),
            U.stack({ w = "grow", f.note() }),
            U.row({ w = "grow", gap = 28, U.hint("menu_ok", "Take"), U.hint("menu_more", "Look at") }),
        })
    end,
        { modal = true, margin = 20, page = f.turn, back = f.leave }
end

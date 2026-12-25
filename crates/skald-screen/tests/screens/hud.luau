return function(U, v)
    return function()
        local now = v()
        local ammo = nil
        if now.armed then
            ammo = U.row({
                gap = 10,
                align = "center",
                U.icon({ icon = now.weapon }),
                U.text(`{now.loaded} / {now.spare}`, "heading", { wrap = false }),
            })
        end
        return U.row({
            w = "grow",
            align = "end",
            U.column({
                gap = 8,
                U.text("Health", "caption", { color = U.color.dim }),
                U.bar({ w = 300, h = 12, value = now.health, color = U.color[now.tone] }),
            }),
            U.fill(),
            ammo,
        })
    end,
        { anchor = "bottom", margin = 40, order = -1 }
end

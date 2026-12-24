-- Alle Erfolge: geschaffte, offene mit ihrem Stand und geheime.
local U = require("skald/ui")
local P = require("skald/ui/pieces")
local feats = require("skald/feats")
local C = U.color
local X = {}
local HIGH = 600

function X.body(_page)
    local have, all = feats.total()
    local grid = { cols = 2, gap = 12, w = "grow" }
    for _, f in feats.list() do
        local text = U.column({ w = "grow", gap = 5 })
        table.insert(text, U.text(f.name, "small", { w = "grow", size = 19, color = if f.done then C.text else C.dim }))
        if f.text ~= "" then table.insert(text, U.text(f.text, "small", { w = "grow", size = 15, color = C.dim })) end
        if f.of and f.of > 1 and not f.done then
            local n = `{P.number(math.floor(f.have))} / {P.number(f.of)}`
            table.insert(text, U.row({
                gap = 12,
                align = "center",
                U.bar({ w = 220, h = 5, value = f.have / f.of }),
                U.text(n, "small", { wrap = false, size = 14, color = C.dim }),
            }))
        end
        local row = U.row({ w = "grow", gap = 18, align = "center" })
        table.insert(row, U.icon({ icon = f.icon, size = 38, color = if f.done then C.accent else C.faint }))
        table.insert(row, text)
        if f.done then table.insert(row, U.icon({ icon = "check", size = 18, color = C.good })) end
        table.insert(grid, U.themed("card", {
            id = "feat_" .. f.id,
            kind = "column",
            w = "grow",
            pad = { 16, 20 },
            focusable = true,
            focus = U.theme.button.focus,
            row,
        }))
    end
    return U.column({
        w = "grow",
        h = HIGH,
        gap = 18,
        U.row({
            w = "grow",
            gap = 18,
            align = "center",
            U.bar({ w = 260, h = 6, value = if all > 0 then have / all else 0 }),
            U.text(`{have} / {all}`, "small", { wrap = false }),
        }),
        U.scroll({ w = "grow", h = HIGH - 44, U.grid(grid) }),
    })
end
function X.open()
    U.show("feats", function()
        return P.page({
            title = tr("ui.page_feats", nil, "Achievements"),
            hints = { { "menu_back", tr("ui.close", nil, "Close") } },
            X.body("feats"),
        })
    end, { modal = true, pause = require("skald/act").send == nil, dim = 0.45, order = 20, rise = 18 })
end
function X.close() U.hide("feats") end

return X

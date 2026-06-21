vim.pack.add({
    "https://github.com/saghen/blink.lib",
    "https://github.com/saghen/blink.cmp",
    "https://github.com/zbirenbaum/copilot.lua",
    "https://github.com/giuxtaposition/blink-cmp-copilot",
})
require("copilot").setup({
    suggestion = { enabled = false },
    panel = { enabled = false },
})

require("blink.cmp").build():wait(60000)
require("blink.cmp").setup({
    appearance = { nerd_font_variant = "mono" },
    completion = {
        accept = { auto_brackets = { enabled = true } },
        documentation = {
            auto_show = true,
            auto_show_delay_ms = 500,
            treesitter_highlighting = true,
        },
        menu = {
            auto_show = true,
            draw = {
                treesitter = { "lsp" },
                columns = { { "kind_icon", "label", "label_description", gap = 1 }, { "kind" } },
                components = {
                    kind_icon = {
                        text = function(ctx)
                            local icon = ctx.kind_icon
                            if ctx.item.source_name == "LSP" then
                                local color_item =
                                    require("nvim-highlight-colors").format(ctx.item.documentation, { kind = ctx.kind })
                                if color_item and color_item.abbr ~= "" then
                                    icon = color_item.abbr
                                end
                            end
                            return icon .. ctx.icon_gap
                        end,
                        highlight = function(ctx)
                            local highlight = "BlinkCmpKind" .. ctx.kind
                            if ctx.item.source_name == "LSP" then
                                local color_item =
                                    require("nvim-highlight-colors").format(ctx.item.documentation, { kind = ctx.kind })
                                if color_item and color_item.abbr_hl_group then
                                    highlight = color_item.abbr_hl_group
                                end
                            end
                            return highlight
                        end,
                    },
                },
            },
        },
        ghost_text = { enabled = true },
    },
    sources = {
        default = { "lsp", "path", "buffer", "snippets", "copilot" },
        providers = {
            copilot = {
                name = "copilot",
                module = "blink-cmp-copilot",
                score_offset = -100,
                async = true,
            },
        },
    },
    snippets = {
        preset = "luasnip",
    },
    signature = { enabled = true },
})

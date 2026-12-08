-- [[ LSP Settings ]]
vim.pack.add({
    "https://github.com/mason-org/mason.nvim",
    "https://github.com/mason-org/mason-lspconfig.nvim",
    "https://github.com/neovim/nvim-lspconfig",
    "https://github.com/rachartier/tiny-inline-diagnostic.nvim",
    -- "https://github.com/seblyng/roslyn.nvim",
})

require("mason").setup({
    registries = {
        "github:Crashdummyy/mason-registry",
        "github:mason-org/mason-registry",
    },
})

require("mason-lspconfig").setup({
    hendlers = {
        function(server_name)
            require("lspconfig")[server_name].setup({
                capabilities = require("blink.cmp").get_lsp_capabilities(),
            })
        end,
    },
})

-- require("roslyn").setup()

vim.lsp.config("lua_ls", {
    settings = {
        Lua = {
            diagnostics = {
                globals = {
                    "vim",
                    "require",
                },
            },
            workspace = {
                library = vim.api.nvim_get_runtime_file("", true),
            },
            telemetry = {
                enable = false,
            },
        },
    },
})

vim.diagnostic.config({
    virtual_text = false,
})

require("tiny-inline-diagnostic").setup({
    prefix = "",
    prefix_highlight = "DiagnosticSignError",
    highlight = "DiagnosticVirtualTextError",
})

-- [[ Formatting Settings ]]
vim.pack.add({
    "https://github.com/stevearc/conform.nvim",
    "https://github.com/Wansmer/treesj",
})

require("mini.ai").setup()
require("mini.comment").setup()
require("mini.move").setup()
-- require("mini.pairs").setup()
require("mini.surround").setup()

require("conform").setup({
    formatters_by_ft = {
        csharp = { "csharpier" },
        lua = { "stylua" },
        python = { "ruff_organize_imports", "ruff_format" },
        javascript = { "prettierd" },
    },
    format_on_save = {
        timeout_ms = 500,
        lsp_fallback = true,
    },
})

require("treesj").setup()

vim.api.nvim_create_autocmd("BufWritePre", {
    pattern = "*",
    callback = function(args)
        require("conform").format({ bufnr = args.buf })
    end,
})
